# ADR-003 在庫データモデル設計

## メタデータ
- **ステータス:** 承認済み
- **日付:** 2026-02-07 (更新)
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (MySQL/SeaORM)
- **関連DDL:** `docs/db/inventory_v0.1.sql`, `docs/db/inventory_v0.2.sql`

## コンテキスト
在庫管理サービスにおいて、在庫情報の保持形式は整合性とパフォーマンスに直結する重要な設計要素である。
要件（`docs/design/requirements.md`）では、現状は「販売可能在庫（available）」のみを管理し、予約在庫などは扱わないとされている。また、売り越しの防止（整合性）と高速なレスポンス（パフォーマンス）の両立が求められる。

加えて、Phase 1においては**在庫管理システム単独での動作**が求められており、画面上で商品名やカテゴリを表示する必要がある。将来構想としては商品サービス（Product Service）との分割・結合が予定されている。

## 検討事項
1. **在庫数の持ち方:** 販売可能数 (`available`) のみを管理するか、物理在庫 (`on_hand`) と引当済 (`reserved`) を分離するか。
2. **監査ログの持ち方:** 現在数のみを持つか、変更履歴（Ledger）を持つか。
3. **商品情報の扱い:** 単独動作のために商品情報をどう保持するか。

## 決定事項

### 1. テーブル設計: 販売可能在庫（Available）中心のモデル
Phase 1（MVP）では、要件に従い「販売可能在庫」を直接管理するシンプルなモデルを採用する。

#### テーブル: `inventory_items`
SKUごとの現在の在庫数を管理する。

| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `sku_id` | BIGINT UNSIGNED | PK | SKU識別子 (外部キーなし: マスターは別サービス) |
| `quantity` | INT | NOT NULL | **販売可能在庫数** |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 作成日時 |
| `last_updated_at` | DATETIME(6) | NOT NULL, DEFAULT ON UPDATE | 最終更新日時 |

- **INDEX:** PRIMARY KEY (`sku_id`)
- **制約:** `CHECK (quantity >= 0)` (DBレベルでの売り越し防止)
- **決定:** 
  - `on_hand` (物理在庫) と `reserved` (引当) の分離は行わず、**`quantity` (Available)** 1カラムで管理する。
  - SKUマスターは別サービス管理のため、FK制約は設けない。

### 2. 商品情報テーブル (Phase 1 暫定対応)
単独稼働要件を満たすため、DB内に商品マスター相当のテーブルを保持する。
**注意:** このテーブルは将来的に「商品サービス」として切り出される対象である。

#### テーブル: `products`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `sku_id` | BIGINT UNSIGNED | PK | SKU識別子 |
| `name` | VARCHAR(255) | NOT NULL | 商品名 |
| `category` | VARCHAR(64) | NOT NULL | カテゴリ |
| `price` | INT UNSIGNED | NOT NULL, DEFAULT 0 | 単価（税抜、円） |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 作成日時 |
| `updated_at` | DATETIME(6) | NOT NULL, DEFAULT ON UPDATE | 更新日時 |

- **INDEX:** PRIMARY KEY (`sku_id`)
- **運用:** Phase 1ではこのテーブルをJoinして画面表示を行う。

### 3. 冪等性制御用テーブル
操作の重複排除を行うためのテーブルを定義する。

#### テーブル: `operation_idempotency`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `operation_id` | VARCHAR(128) | PK | 操作ID (クライアント生成, `[A-Za-z0-9-]`) |
| `sku_id` | BIGINT UNSIGNED | NOT NULL | 操作対象SKU |
| `operation_type` | ENUM | NOT NULL | 操作種別 ('DECREASE', 'COMPENSATE', 'INITIAL_LOAD', 'ADJUSTMENT') |
| `quantity` | INT | NOT NULL, CHECK > 0 | 処理数量 (過剰補償防止用) |
| `target_operation_id` | VARCHAR(128) | NULL | 補償対象ID (COMPENSATE時のみ) |
| `status` | ENUM | NOT NULL | 処理結果 ('APPLIED', 'FAILED') |
| `error_code` | VARCHAR(64) | NULL | 失敗時のエラーコード |
| `error_message` | VARCHAR(255) | NULL | 失敗時のエラーメッセージ |
| `seen_count` | BIGINT UNSIGNED | NOT NULL, DEFAULT 1 | 同一IDの呼び出し回数（重複検知用） |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 初回作成日時 (TTL用) |
| `last_seen_at` | DATETIME(6) | NOT NULL, DEFAULT | 最終呼び出し日時 |

- **INDEX:** 
  - PRIMARY KEY (`operation_id`)
  - INDEX (`created_at`) - TTLクリーンアップ用
  - INDEX (`sku_id`, `created_at`) - SKU別検索用
  - INDEX (`target_operation_id`) - 補償追跡用
- **制約:**
  - `operation_id` および `target_operation_id` は `[A-Za-z0-9-]{1,128}` 形式 (REGEXP CHECK)
- **運用:** 7日経過したレコードを定期バッチで削除する。

### 4. 監査ログテーブル
在庫変動の全履歴を記録する（要件 6.3 参照）。

#### テーブル: `inventory_ledger`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `id` | BIGINT UNSIGNED | PK, AUTO_INCREMENT | ログID |
| `operation_id` | VARCHAR(128) | NOT NULL | 関連操作ID |
| `target_operation_id` | VARCHAR(128) | NULL | 補償対象の操作ID (COMPENSATE時のみ) |
| `sku_id` | BIGINT UNSIGNED | NOT NULL | 対象SKU |
| `operation_type` | ENUM | NOT NULL | 操作種別 ('DECREASE', 'COMPENSATE', 'INITIAL_LOAD', 'ADJUSTMENT') |
| `change_amount` | INT | NOT NULL | 変動量 (例: -2, +5) |
| `before_quantity` | INT | NOT NULL | 変更前の在庫数 |
| `after_quantity` | INT | NOT NULL | 変更後の在庫数 |
| `reason` | VARCHAR(255) | NULL | 調整理由（ADJUSTMENT時の監査用） |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 記録日時 |

- **INDEX:**
  - PRIMARY KEY (`id`)
  - INDEX (`operation_id`) - 追跡用
  - INDEX (`target_operation_id`) - 補償追跡用
  - INDEX (`sku_id`, `created_at`) - SKU別履歴参照用
- **制約:**
  - `operation_id` および `target_operation_id` は `[A-Za-z0-9-]{1,128}` 形式 (REGEXP CHECK)
- **備考:** 主キーはPhase 1では `AUTO_INCREMENT` を採用するが、将来的なシャーディング等の要件が出た場合はSnowflake ID等を検討する。

## 代替案の検討

### 代替案1: 物理在庫と予約在庫の分離 (`on_hand`, `reserved`)
- **メリット:** 物理的な在庫数と、論理的な引当数を区別でき、WMS等との連携が容易。
- **デメリット:** 「販売可能数」を算出するために計算が必要 (`on_hand - reserved`)。ロック範囲や更新ロジックが若干複雑化する。
- **判断:** 今回の要件（在庫引当サービスとしての即応性重視）ではオーバーエンジニアリングとなるため、Phase 1では採用しない。

## 影響
- **ポジティブ:** シンプルな構造により、開発速度と実行速度（クエリの単純さ）が向上する。
- **ネガティブ:** 「物理的にはあるが予約済み」といった状態を区別できないため、WMS同期時には変換ロジックが必要になる可能性がある。

## 将来の拡張 / TODO
- **Product Serviceとの結合 (Migration Strategy):**
  - **TODO:** 将来的に `products` テーブルは廃止し、商品サービスへのAPIコールまたはデータ同期基盤（CDC等）へ移行する。
  - アプリケーションコード（Repository層）では、商品情報の取得元を抽象化しておき、移行時の影響を局所化する。
- **楽観ロック:** 必要に応じて `inventory_items` に `version` カラムを追加し、CAS (Compare-And-Swap) 制御を導入する。

## 改訂履歴
| 日付 | 変更内容 |
|------|----------|
| 2026-02-05 | 初版作成 |
| 2026-02-07 | DDL (inventory_v0.1.sql) との整合性確保 |
| 2026-02-07 | Phase 1 単独稼働要件対応: `products` テーブル定義追加 (暫定対応) |
| 2026-02-21 | ADR-009対応: `users`, `refresh_tokens` テーブル追加 (inventory_v0.2.sql) |
