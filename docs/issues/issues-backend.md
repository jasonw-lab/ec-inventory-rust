# バックエンドAPI・画面実装 Issue一覧

> 更新日: 2026-02-08
> 参照: `docs/design/requirements.md`, `docs/design/ui-design.md`, `docs/adr/`

---

## 前提条件

**フロントエンド:**
- 既存のベースダッシュボード（共通基盤）を使用
- 0から作成するのではなく、既存フレームワークへの画面追加・改修
- 共通コンポーネント（テーブル、フォーム、ナビゲーション等）は再利用

**バックエンド:**
- Rust + Axum + SeaORM + MySQL
- 新規プロジェクトとして構築

---

## Phase 1-A: バックエンド基盤実装（画面非依存）

> **優先実装**: まずこのフェーズを完了させる

---

### ISSUE-001: プロジェクト基盤構築
**ラベル:** `infrastructure`, `phase-1a`, `high-priority`

**概要:**
Rustプロジェクトの基盤セットアップ、データベース構築、設定管理の実装。

**実装内容:**
- [ ] **プロジェクト構造**
  - ADR-002に従ったディレクトリ構成作成
  - Cargo.tomlの依存関係設定（axum, tokio, sea-orm, serde, tracing, thiserror）
  - モジュール構成: api/, domain/, service/, repository/, infrastructure/

- [ ] **データベースセットアップ**
  - SeaORMマイグレーションファイル作成
    - `inventory_items` テーブル（sku_id, quantity, last_updated_at）
    - `operation_idempotency` テーブル（冪等性管理）
    - `inventory_ledger` テーブル（監査ログ）
  - インデックス設定（ADR-003準拠）
  - デモデータSQL作成
  - コネクションプール設定（infrastructure/persistence/database.rs）

- [ ] **設定管理**
  - config/settings.rs実装
  - 環境変数サポート: DATABASE_URL, SERVER_HOST/PORT, LOG_LEVEL, IDEMPOTENCY_TTL_DAYS
  - 設定バリデーション

- [ ] **インフラストラクチャ**
  - tracing初期化（JSON形式）
  - エントリーポイント（main.rs）実装
  - グレースフルシャットダウン
  - Docker & docker-compose設定

**受入基準:**
- プロジェクトがビルド・起動できる
- データベースマイグレーションが正常実行できる
- 環境変数から設定を読み込める
- ヘルスチェックエンドポイント（/health, /ready）が応答する

**参照:**
- ADR-001: 技術スタック
- ADR-002: フォルダ構成
- ADR-003: データモデル

---

### ISSUE-002: ドメイン層実装
**ラベル:** `domain`, `phase-1a`, `high-priority`

**概要:**
ビジネスロジックのコア部分となるドメインモデルと値オブジェクトの実装。

**実装内容:**
- [ ] **domain/inventory.rs**
  - `SkuId` 値オブジェクト（BIGINT UNSIGNED, 1..=u64::MAX）
  - `Quantity` 値オブジェクト（i32, 0..=2,147,483,647）
  - `InventoryItem` エンティティ
  - バリデーションロジック

- [ ] **domain/idempotency.rs**
  - `OperationId` 値オブジェクト（1..128文字, [A-Za-z0-9-]）
  - `OperationType` enum（DECREASE, COMPENSATE, INQUIRE）
  - `IdempotencyRecord` エンティティ
  - コンフリクト検証ロジック

- [ ] **domain/ledger.rs**
  - `LedgerEntry` エンティティ
  - `OperationType` enum（DECREASE, COMPENSATE, INITIAL_LOAD, ADJUSTMENT）

- [ ] **domain/error.rs**
  - ドメインエラー型定義
  - エラーメッセージ

**受入基準:**
- 値オブジェクトのバリデーションが正しく動作する
- ユニットテストで90%以上のカバレッジ
- 不正な値（0, 負数, 範囲外）が適切にエラーとなる

**依存:** ISSUE-001

**参照:**
- docs/design/requirements.md §3, §4.1
- ADR-003: データモデル

---

### ISSUE-003: リポジトリ層実装
**ラベル:** `repository`, `phase-1a`, `high-priority`

**概要:**
データアクセス層の実装（トレイト定義と実装）。

**実装内容:**
- [ ] **repository/traits.rs**
  - `InventoryRepository` トレイト（find_for_update, update, find_by_id）
  - `IdempotencyRepository` トレイト（find_by_id, insert, check_conflict）
  - `LedgerRepository` トレイト（insert, find_by_operation_id, find_by_sku）
  - 非同期メソッド定義（&DatabaseTransaction引数）

- [ ] **repository/inventory_repo.rs**
  - InventoryRepository実装
  - SELECT ... FOR UPDATE（悲観ロック）
  - 原子的UPDATE（quantity >= ?の条件付き）
  - SeaORM Entity ↔ Domain変換

- [ ] **repository/idempotency_repo.rs**
  - IdempotencyRepository実装
  - 冪等性チェック（operation_id検索）
  - コンフリクト検出（同一ID・異なるパラメータ）
  - TTLクリーンアップ用メソッド

- [ ] **repository/ledger_repo.rs**
  - LedgerRepository実装
  - 監査ログ記録（before/after quantity含む）
  - 履歴検索（operation_id, sku_id, 日時範囲）

**受入基準:**
- 統合テストでDB操作が正常に動作する
- 悲観ロックによる排他制御が機能する
- 冪等性レコードの重複検出が動作する
- TestContainersを使った自動テストが通る

**依存:** ISSUE-001, ISSUE-002

**参照:**
- ADR-001: §5（悲観ロック）
- ADR-003: テーブル設計

---

### ISSUE-004: サービス層実装（在庫操作）
**ラベル:** `service`, `phase-1a`, `high-priority`

**概要:**
在庫減算・補償・照会のユースケース実装。

**実装内容:**
- [ ] **service/inventory_service.rs**
  - `decrease()` メソッド実装
    - トランザクション開始（REPEATABLE READ）
    - 冪等性チェック（既処理ならスキップ）
    - 悲観ロック取得（find_for_update）
    - 在庫充足確認（quantity >= requested）
    - 在庫減算（atomic update）
    - 冪等性レコード保存
    - 監査ログ記録
    - トランザクションコミット

  - `compensate()` メソッド実装
    - トランザクション開始
    - 冪等性チェック
    - target_operation_id検証（DECREASE存在確認）
    - 過剰補償防止（quantity <= 元の減算量）
    - オーバーフロー防止（quantity + current <= 2,147,483,647）
    - 在庫加算（atomic update）
    - 冪等性レコード保存（target_operation_id紐付け）
    - 監査ログ記録
    - トランザクションコミット

  - `get_inventory()` メソッド実装
    - SKU存在確認
    - 現在の在庫数・最終更新日時取得

- [ ] **service/error.rs**
  - ServiceError型定義
  - DomainError → ServiceError変換

**受入基準:**
- 在庫減算が正常に動作し、在庫不足時にエラーとなる
- 補償が正常に動作し、過剰補償がエラーとなる
- 同一operation_idの再送が冪等に処理される（二重更新なし）
- 同一SKUへの並行リクエストで売り越しが発生しない
- トランザクションロールバックが正常に機能する

**依存:** ISSUE-002, ISSUE-003

**参照:**
- docs/design/requirements.md §4.2, §4.3, §4.4
- ADR-001: §5（悲観ロック）

---

### ISSUE-005: 公開API実装（マイクロサービス間通信）
**ラベル:** `api`, `public`, `phase-1a`, `high-priority`

**概要:**
マイクロサービス間通信用の公開REST API実装（/v1/inventory/*）。画面非依存の基本API。

**実装内容:**
- [ ] **api/dto/request.rs & response.rs**
  - `DecreaseRequest` (operation_id, sku_id, quantity)
  - `DecreaseResponse` (operation_id, sku_id, result, current_quantity, processed_at)
  - `CompensateRequest` (operation_id, target_operation_id, sku_id, quantity)
  - `CompensateResponse`
  - `InventoryResponse` (sku_id, quantity, last_updated_at)
  - `ErrorResponse` (code, message, details)

- [ ] **api/error.rs**
  - ApiError enum（VALIDATION_ERROR, OPERATION_ID_MISMATCH, SKU_NOT_FOUND, CONCURRENCY_CONFLICT, INSUFFICIENT_STOCK, EXCESSIVE_COMPENSATION, INTERNAL_ERROR）
  - IntoResponse実装（HTTPステータスコードマッピング）
  - ServiceError → ApiError変換

- [ ] **api/handlers/decrease.rs**
  - POST /v1/inventory/decrease
  - リクエストバリデーション
  - service.decrease()呼び出し
  - レスポンス生成

- [ ] **api/handlers/compensate.rs**
  - POST /v1/inventory/compensate
  - リクエストバリデーション
  - service.compensate()呼び出し
  - レスポンス生成

- [ ] **api/handlers/query.rs**
  - GET /v1/inventory/{sku_id}
  - service.get_inventory()呼び出し
  - Cache-Control: no-store, no-cache ヘッダ設定

- [ ] **api/routes.rs**
  - ルーティング設定（/v1/* プレフィックス）
  - ミドルウェア設定（tracing, JSON処理）
  - タイムアウト設定（30秒）

**受入基準:**
- POST /v1/inventory/decrease が正常動作する（200, 409, 422応答）
- POST /v1/inventory/compensate が正常動作する
- GET /v1/inventory/{sku_id} が正常動作する（200, 404応答）
- バリデーションエラーが400を返す
- E2Eテストが全て通る

**依存:** ISSUE-004

**参照:**
- ADR-004: API設計
- docs/design/requirements.md §4

---

## Phase 1-B: 画面実装（API/UI分離）

> **実装順序**: バックエンド基盤（ISSUE-001～005）完了後に着手
> **構成**: 各画面をAPI（バックエンド）とUI（フロントエンド）の2つのIssueに分離
> **フロントエンド**: 既存ベースダッシュボードへの画面追加・改修

---

### SCR-001: ダッシュボード画面

#### ISSUE-007-API: SCR-001 ダッシュボード画面API
**GitHub Issue:** #7
**ラベル:** `api`, `dashboard`, `phase-1b`, `medium-priority`

**概要:**
運用管理者向けダッシュボード画面のバックエンドAPI実装。

**対応画面:** SCR-001（ダッシュボード）

**実装内容:**
- [ ] **GET /admin/dashboard/summary**
  - 総SKU数（inventory_itemsレコード数）
  - 在庫切れSKU数（quantity = 0）
  - 低在庫SKU数（quantity < 閾値、設定値取得）
  - 前回比（増減）計算

- [ ] **GET /admin/dashboard/alerts**
  - 在庫切れアラート一覧
  - 低在庫警告一覧
  - エラー多発検知（冪等性レコードFAILED件数）

- [ ] **GET /admin/dashboard/chart-data**
  - 直近24時間の在庫変動グラフデータ
  - inventory_ledgerから時間別集計（DECREASE/COMPENSATE件数）
  - 1時間単位で集計

**受入基準:**
- ダッシュボードサマリーが正しい値を返す
- アラート一覧が取得できる
- グラフデータがJSON形式で返される

**依存:** ISSUE-003, ISSUE-004

**参照:** docs/design/ui-design.md §4.1

---

#### ISSUE-007-UI: SCR-001 ダッシュボード画面UI
**GitHub Issue:** #23
**ラベル:** `ui`, `dashboard`, `phase-1b`, `medium-priority`

**概要:**
運用管理者向けダッシュボード画面のフロントエンドUI実装。

**対応画面:** SCR-001（ダッシュボード）

**実装内容:**
- [ ] ナビゲーションメニューに「在庫管理」追加
- [ ] ダッシュボードページ追加（既存レイアウト流用）
- [ ] サマリーカード表示（既存カードコンポーネント使用）
- [ ] 在庫変動グラフ追加（既存グラフライブラリ使用）
- [ ] アラート一覧表示（既存アラートコンポーネント使用）
- [ ] 自動更新機能追加（1分間隔）

**受入基準:**
- ベースダッシュボードのナビゲーションから在庫ダッシュボードにアクセスできる
- 既存のUIスタイルと統一されている
- 各データが正しく表示される

**依存:** ISSUE-007-API

**参照:** docs/design/ui-design.md §4.1

---

### SCR-002/003: 在庫管理画面

#### ISSUE-008-API: SCR-002/003 在庫管理画面API
**GitHub Issue:** #8
**ラベル:** `api`, `inventory`, `phase-1b`, `high-priority`

**概要:**
在庫一覧・詳細・調整機能のバックエンドAPI実装。

**対応画面:** SCR-002（在庫一覧）、SCR-003（在庫詳細・調整）

**実装内容:**
- [ ] **GET /admin/inventory**
  - クエリパラメータ: sku_id（完全一致）, status（在庫状態フィルタ）, sort（並び順）, page, per_page
  - ページネーション対応（デフォルト20件）
  - フィルタリング: 全て/在庫切れ/低在庫/正常
  - ソート: SKU昇順/在庫少順/更新日時降順

- [ ] **GET /admin/inventory/{sku_id}**
  - 在庫詳細取得
  - 基本情報（sku_id, quantity, created_at, last_updated_at）

- [ ] **POST /admin/inventory/{sku_id}/adjustments**
  - 在庫調整実行
  - リクエスト: adjustment_type（増加/減少）, quantity, reason
  - operation_id自動生成（adj-{UUID}形式）
  - 楽観ロックチェック（last_updated_at検証）
  - inventory_ledgerに記録（operation_type = ADJUSTMENT）

- [ ] **GET /admin/inventory/{sku_id}/history**
  - 個別SKUの変動履歴取得（最新N件）
  - ページネーション対応

**受入基準:**
- 在庫一覧検索が正常動作する（フィルタ・ソート・ページネーション）
- 在庫詳細が取得できる
- 在庫調整が正常実行でき、監査ログに記録される
- 楽観ロック競合時に409を返す

**依存:** ISSUE-003, ISSUE-004

**参照:** docs/design/ui-design.md §4.2, §4.3

---

#### ISSUE-008-UI: SCR-002/003 在庫管理画面UI
**GitHub Issue:** #24
**ラベル:** `ui`, `inventory`, `phase-1b`, `high-priority`

**概要:**
在庫一覧・詳細・調整機能のフロントエンドUI実装。

**対応画面:** SCR-002（在庫一覧）、SCR-003（在庫詳細・調整）

**実装内容:**
- [ ] 在庫一覧ページ追加
  - 検索フォーム追加（既存フォームコンポーネント使用）
  - データテーブル追加（既存テーブルコンポーネント使用）
  - ページネーション追加（既存コンポーネント使用）
  - 状態バッジ表示（既存バッジコンポーネント使用）

- [ ] 在庫詳細・調整ページ追加
  - 基本情報表示（既存カードレイアウト使用）
  - 在庫調整フォーム追加（既存フォームコンポーネント使用）
  - 確認ダイアログ追加（既存モーダルコンポーネント使用）
  - 直近変動履歴表示（既存テーブルコンポーネント使用）
  - エラー表示（既存トーストコンポーネント使用）

**受入基準:**
- 一覧画面で検索・フィルタが正常動作する
- 詳細画面で在庫調整が実行できる
- 既存ダッシュボードのUIスタイルと統一されている
- 競合時に再読込メッセージが表示される

**依存:** ISSUE-008-API

**参照:** docs/design/ui-design.md §4.2, §4.3

---

### SCR-004: 変動履歴画面

#### ISSUE-009-API: SCR-004 変動履歴画面API
**GitHub Issue:** #9
**ラベル:** `api`, `ledger`, `phase-1b`, `medium-priority`

**概要:**
在庫変動履歴（台帳）の検索・表示機能のバックエンドAPI実装。

**対応画面:** SCR-004（変動履歴）

**実装内容:**
- [ ] **GET /admin/ledger**
  - クエリパラメータ: sku_id, operation_type[], start_date, end_date, operation_id, page, per_page
  - inventory_ledger検索
  - ページネーション対応
  - 複数operation_typeフィルタ対応（チェックボックス）
  - 日時範囲検索
  - operation_id前方一致検索

- [ ] **GET /admin/ledger/export**
  - CSV出力（Content-Disposition: attachment）
  - 検索条件を引き継ぎ
  - 最大10,000件まで

**受入基準:**
- 変動履歴検索が正常動作する（複数条件フィルタ）
- CSV出力が正しいフォーマットで出力される

**依存:** ISSUE-003

**参照:** docs/design/ui-design.md §4.4

---

#### ISSUE-009-UI: SCR-004 変動履歴画面UI
**GitHub Issue:** #25
**ラベル:** `ui`, `ledger`, `phase-1b`, `medium-priority`

**概要:**
在庫変動履歴（台帳）の検索・表示機能のフロントエンドUI実装。

**対応画面:** SCR-004（変動履歴）

**実装内容:**
- [ ] 変動履歴ページ追加
  - 検索フォーム追加（既存フォームコンポーネント使用）
  - データテーブル追加（既存テーブルコンポーネント使用）
  - ページネーション追加（既存コンポーネント使用）
  - CSV出力ボタン追加
  - operation_idリンク追加（冪等性レコード画面へ）
  - SKUリンク追加（在庫詳細画面へ）

**受入基準:**
- 検索・フィルタが正常動作する
- CSV出力ができる
- リンクで他画面へ遷移できる
- 既存ダッシュボードのUIスタイルと統一されている

**依存:** ISSUE-009-API

**参照:** docs/design/ui-design.md §4.4

---

### SCR-005: 冪等性レコード画面

#### ISSUE-010-API: SCR-005 冪等性レコード画面API
**GitHub Issue:** #10
**ラベル:** `api`, `idempotency`, `phase-1b`, `low-priority`

**概要:**
冪等性レコードの調査画面のバックエンドAPI実装。開発者/SRE向け。

**対応画面:** SCR-005（冪等性レコード）

**実装内容:**
- [ ] **GET /admin/idempotency-records**
  - クエリパラメータ: operation_id, status[], type[], page, per_page
  - operation_idempotency検索
  - 完全一致または前方一致
  - ステータスフィルタ（APPLIED/SKIPPED/FAILED）
  - 操作種別フィルタ（DECREASE/COMPENSATE/INQUIRE）

- [ ] **GET /admin/idempotency-records/{operation_id}**
  - 詳細情報取得
  - エラーメッセージ等の詳細表示用

**受入基準:**
- 冪等性レコード検索が正常動作する
- 詳細情報が取得できる

**依存:** ISSUE-003

**参照:** docs/design/ui-design.md §4.5

---

#### ISSUE-010-UI: SCR-005 冪等性レコード画面UI
**GitHub Issue:** #26
**ラベル:** `ui`, `idempotency`, `phase-1b`, `low-priority`

**概要:**
冪等性レコードの調査画面のフロントエンドUI実装。開発者/SRE向け。

**対応画面:** SCR-005（冪等性レコード）

**実装内容:**
- [ ] 冪等性レコードページ追加（開発者メニュー配下）
  - 検索フォーム追加（既存フォームコンポーネント使用）
  - データテーブル追加（既存テーブルコンポーネント使用）
  - ページネーション追加（既存コンポーネント使用）
  - 詳細パネル追加（既存パネルコンポーネント使用）
  - エラーメッセージ表示（既存アラートコンポーネント使用）

**受入基準:**
- 検索が正常動作する
- 詳細パネルが表示される
- 既存ダッシュボードのUIスタイルと統一されている

**依存:** ISSUE-010-API

**参照:** docs/design/ui-design.md §4.5

---

### SCR-006: データインポート画面

#### ISSUE-011-API: SCR-006 データインポート画面API
**GitHub Issue:** #11
**ラベル:** `api`, `import`, `phase-1b`, `medium-priority`

**概要:**
CSVによる一括データインポート機能のバックエンドAPI実装。

**対応画面:** SCR-006（データインポート）

**実装内容:**
- [ ] **POST /admin/import/preview**
  - CSVアップロード（multipart/form-data）
  - パース・バリデーション
  - プレビューデータ生成（SKU ID, 数量, 現在在庫, 処理内容, ステータス）
  - エラー行検出
  - 統計情報（有効件数/エラー件数/スキップ件数）

- [ ] **POST /admin/import/execute**
  - インポート実行
  - インポート種別: 新規追加のみ/上書き/差分調整
  - 最大10,000行制限
  - 部分失敗時は有効行のみ処理（ロールバックなし）
  - inventory_ledgerに記録（INITIAL_LOADまたはADJUSTMENT）
  - 進捗バー用のレスポンス（処理件数）

**受入基準:**
- CSVプレビューが正常動作する（エラー検出含む）
- CSVインポートが正常実行され、監査ログに記録される
- 不正なCSV（SKU ID不正、数量不正）がエラーとなる

**依存:** ISSUE-003, ISSUE-004

**参照:** docs/design/ui-design.md §4.6

---

#### ISSUE-011-UI: SCR-006 データインポート画面UI
**GitHub Issue:** #27
**ラベル:** `ui`, `import`, `phase-1b`, `medium-priority`

**概要:**
CSVによる一括データインポート機能のフロントエンドUI実装。

**対応画面:** SCR-006（データインポート）

**実装内容:**
- [ ] データインポートページ追加
  - CSVファイルアップロード追加（既存ファイルアップロードコンポーネント使用）
  - インポート種別選択追加（既存ラジオボタンコンポーネント使用）
  - CSVフォーマット説明追加
  - テンプレートダウンロードボタン追加
  - プレビューテーブル追加（既存テーブルコンポーネント使用）
  - 統計情報表示追加
  - 進捗バー追加（既存プログレスバーコンポーネント使用）

**受入基準:**
- ファイルアップロードが正常動作する
- プレビューが表示される
- インポート実行ができる
- 既存ダッシュボードのUIスタイルと統一されている

**依存:** ISSUE-011-API

**参照:** docs/design/ui-design.md §4.6

---

### SCR-007: システム設定画面

#### ISSUE-012-API: SCR-007 システム設定画面API
**GitHub Issue:** #12
**ラベル:** `api`, `settings`, `phase-1b`, `low-priority`

**概要:**
システム設定（低在庫閾値等）の管理画面のバックエンドAPI実装。

**対応画面:** SCR-007（システム設定）

**実装内容:**
- [ ] **GET /admin/settings**
  - システム設定取得
  - 低在庫閾値（default: 10）
  - 冪等性TTL（default: 7日）

- [ ] **PUT /admin/settings**
  - システム設定更新
  - バリデーション（閾値: 0以上、TTL: 1日以上）

**受入基準:**
- システム設定の取得・更新が正常動作する
- バリデーションが動作する

**依存:** ISSUE-001

**参照:** docs/design/ui-design.md §4.7（システム設定）

---

#### ISSUE-012-UI: SCR-007 システム設定画面UI
**GitHub Issue:** #28
**ラベル:** `ui`, `settings`, `phase-1b`, `low-priority`

**概要:**
システム設定（低在庫閾値等）の管理画面のフロントエンドUI実装。

**対応画面:** SCR-007（システム設定）

**実装内容:**
- [ ] システム設定ページ追加
  - 設定フォーム追加（既存フォームコンポーネント使用）
  - バリデーション追加
  - 保存ボタン追加（既存ボタンコンポーネント使用）
  - 成功メッセージ表示（既存トーストコンポーネント使用）

**受入基準:**
- 設定変更ができる
- 保存成功メッセージが表示される
- 既存ダッシュボードのUIスタイルと統一されている

**依存:** ISSUE-012-API

**参照:** docs/design/ui-design.md §4.7（システム設定）

---

## 実装優先順位と推奨順序

### Phase 1-A: バックエンド基盤（必須・最優先）【完了】

```
ISSUE-001（基盤構築）     ✅ 完了
    ↓
ISSUE-002（ドメイン層）   ✅ 完了
    ↓
ISSUE-003（リポジトリ層） ✅ 完了
    ↓
ISSUE-004（サービス層）   ✅ 完了
    ↓
ISSUE-005（公開API）      ✅ 完了 ← マイクロサービス間通信に必須
```

> **Note:** ISSUE-006（運用機能）はPhase 1-C（Phase 1-B完了後）に実装

### Phase 1-B: 画面実装（API/UI分離・画面単位で順次実装）

> **実装方針**: 各画面はAPI→UIの順で実装。1画面完了後に次の画面へ進む。

```
【実装順序】

1. 在庫管理画面（高優先度・運用に必須）
   ISSUE-008-API（在庫管理画面API）  #8
       ↓
   ISSUE-008-UI （在庫管理画面UI）   #24

2. ダッシュボード画面（中優先度）
   ISSUE-007-API（ダッシュボード画面API）  #7
       ↓
   ISSUE-007-UI （ダッシュボード画面UI）   #23

3. 変動履歴画面（中優先度）
   ISSUE-009-API（変動履歴画面API）  #9
       ↓
   ISSUE-009-UI （変動履歴画面UI）   #25

4. データインポート画面（中優先度）
   ISSUE-011-API（データインポート画面API）  #11
       ↓
   ISSUE-011-UI （データインポート画面UI）   #27

5. 冪等性レコード画面（低優先度・デバッグ用）
   ISSUE-010-API（冪等性レコード画面API）  #10
       ↓
   ISSUE-010-UI （冪等性レコード画面UI）   #26

6. システム設定画面（低優先度・後回し可）
   ISSUE-012-API（システム設定画面API）  #12
       ↓
   ISSUE-012-UI （システム設定画面UI）   #28
```

### Phase 1-C: 運用機能（Phase 1-B完了後）

```
ISSUE-006（運用機能）← トレーシング、メトリクス、冪等性クリーンアップ
```

---

## サマリー

| フェーズ | カテゴリ | Issue数 | ステータス | 備考 |
|---------|---------|---------|-----------|------|
| **Phase 1-A** | バックエンド基盤 | **5** | **完了** | 画面非依存、最優先実装 |
| **Phase 1-B** | 画面API | **6** | 未着手 | バックエンドAPI (#7-12) |
| **Phase 1-B** | 画面UI | **6** | 未着手 | フロントエンドUI (#23-28) |
| **Phase 1-C** | 運用機能 | **1** | 未着手 | Phase 1-B完了後に実装 |
| **Phase 2** | セキュリティ・拡張 | **-** | 未着手 | 認証、性能検証等 |

### Phase 1-A（バックエンド基盤）の実装範囲【完了】
- プロジェクト基盤（Rust + Axum + SeaORM + MySQL）
- ドメイン駆動設計によるコアロジック
- 悲観ロックによる在庫操作（売り越し防止）
- 冪等性保証（operation_id）
- 監査ログ（inventory_ledger）
- 公開API（マイクロサービス間通信）

### Phase 1-B（画面実装）の実装範囲
- **API（6 Issues）**: 各画面のバックエンドAPI実装（#7-12）
- **UI（6 Issues）**: 既存ベースダッシュボードへの画面追加・改修（#23-28）
- 既存コンポーネント（テーブル、フォーム、モーダル等）の再利用
- UIスタイルの統一
- API→UIの順で実装（並行開発も可能）

### Phase 1-C（運用機能）の実装範囲
- **ISSUE-006: 運用機能実装**（トレーシング、メトリクス、冪等性クリーンアップ）
- Phase 1-B完了後に実装

### Phase 2（セキュリティ・拡張）
- セキュリティ実装（認証・認可・レート制限）
- 負荷テスト・性能検証
- Kubernetesデプロイ設定
- データベースマイグレーション戦略
- Seata連携（分散トランザクション統合）

---

## 技術スタック

**バックエンド:**
- Rust + Axum + SeaORM + MySQL
- 悲観ロック（SELECT ... FOR UPDATE）
- 冪等性保証（operation_id）
- 監査ログ（inventory_ledger）
- Prometheus（メトリクス）※Phase 2
- OpenTelemetry（トレーシング）※Phase 2

**フロントエンド:**
- 既存ベースダッシュボードのフレームワークを使用
- 既存共通コンポーネント（テーブル、フォーム、モーダル、ナビゲーション等）を再利用
- UIスタイル・デザインパターンの統一

> フロントエンドは既存ベースダッシュボードへの画面追加・改修のため、0からの構築は不要
