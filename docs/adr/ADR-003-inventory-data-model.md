# ADR-003 在庫データモデル設計

## メタデータ
- **ステータス:** 提案中
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (MySQL/SeaORM)

## コンテキスト
在庫管理サービスにおいて、在庫情報の保持形式は整合性とパフォーマンスに直結する重要な設計要素である。
要件（`docs/design/requirements.md`）では、現状は「販売可能在庫（available）」のみを管理し、予約在庫などは扱わないとされている。また、売り越しの防止（整合性）と高速なレスポンス（パフォーマンス）の両立が求められる。

## 検討事項
1. **在庫数の持ち方:** 販売可能数 (`available`) のみを管理するか、物理在庫 (`on_hand`) と引当済 (`reserved`) を分離するか。
2. **監査ログの持ち方:** 現在数のみを持つか、変更履歴（Ledger）を持つか。

## 決定事項

### 1. テーブル設計: 販売可能在庫（Available）中心のモデル
Phase 1（MVP）では、要件に従い「販売可能在庫」を直接管理するシンプルなモデルを採用する。

#### テーブル: `inventory_items`
SKUごとの現在の在庫数を管理する。

| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `sku_id` | BIGINT UNSIGNED | PK | SKU識別子 |
| `quantity` | INT | NOT NULL | **販売可能在庫数** (負数を許容しないチェック制約を入れるかどうかは要検討、アプリ側で制御) |
| `last_updated_at` | DATETIME | NOT NULL | 最終更新日時 |

- **決定:** `on_hand` (物理在庫) と `reserved` (引当) の分離は行わず、**`quantity` (Available)** 1カラムで管理する。
- **理由:**
    - 要件が「販売可能在庫を単一の数として扱う」と定義されているため。
    - 計算(`on_hand - reserved`)が不要で、参照(Read)および更新(Write)時のロック判定がシンプルかつ高速になる。
    - 将来予約在庫が必要になった場合は、カラム追加 (`reserved_qty`) またはテーブル分離で対応可能。

### 2. 冪等性制御用テーブル
操作の重複排除を行うためのテーブルを定義する。

#### テーブル: `operation_idempotency`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `operation_id` | VARCHAR(128) | PK | 操作ID (クライアント生成) |
| `sku_id` | BIGINT UNSIGNED | NOT NULL | 操作対象SKU |
| `type` | ENUM | NOT NULL | 操作種別 ('DECREASE', 'COMPENSATE') |
| `status` | ENUM | NOT NULL | 処理結果 ('APPLIED', 'SKIPPED_DUPLICATE', 'FAILED') |
| `created_at` | DATETIME | NOT NULL | 作成日時 (TTL用) |

### 3. (Optional) 監査ログテーブル
在庫変動の全履歴を記録する（要件 6.3 参照）。

#### テーブル: `inventory_ledger`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `id` | BIGINT | PK, AUTO_INCREMENT | ログID |
| `operation_id` | VARCHAR(128) | KEY | 関連操作ID |
| `sku_id` | BIGINT UNSIGNED | | 対象SKU |
| `change_amount` | INT | NOT NULL | 変動量 (例: -1, +5) |
| `before_quantity` | INT | NOT NULL | 変更前の在庫数 |
| `after_quantity` | INT | NOT NULL | 変更後の在庫数 |
| `created_at` | DATETIME | NOT NULL | 記録日時 |

## 代替案の検討

### 代替案1: 物理在庫と予約在庫の分離 (`on_hand`, `reserved`)
- **メリット:** 物理的な在庫数と、論理的な引当数を区別でき、WMS等との連携が容易。
- **デメリット:** 「販売可能数」を算出するために計算が必要 (`on_hand - reserved`)。ロック範囲や更新ロジックが若干複雑化する。
- **判断:** 今回の要件（在庫引当サービスとしての即応性重視）ではオーバーエンジニアリングとなるため、Phase 1では採用しない。

## 影響
- **ポジティブ:** シンプルな構造により、開発速度と実行速度（クエリの単純さ）が向上する。
- **ネガティブ:** 「物理的にはあるが予約済み」といった状態を区別できないため、WMS同期時には変換ロジックが必要になる可能性がある。

## 次のアクション
- `inventory_v1.sql` (DDL) の作成。
