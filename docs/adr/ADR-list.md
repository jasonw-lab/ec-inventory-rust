# ADR 検討リスト（在庫管理サービス）

> 要件: `docs/design/requirements.md`  
> 更新日: 2026-02-04

---

## 凡例

- **ステータス**: 承認済み / 未作成 / 検討中
- **フェーズ**: Phase1（MVP） / Phase2（本番準備） / Phase3（統合）

---

## ADR 一覧（実装順）

| # | ADR | ステータス | フェーズ | 概要 | 依存 |
|---|-----|-----------|----------|------|------|
| 1 | ADR-001 技術スタック選定 | 承認済み | - | Rust/Axum/MySQL/SeaORM/悲観ロック | - |
| 2 | ADR-002 Rustアプリフォルダ構成 | 未作成 | Phase1 | ディレクトリ構成・モジュール分割 | ADR-001 |
| 3 | ADR-003 在庫データモデル | 未作成 | Phase1 | テーブル設計/available vs on_hand | ADR-001 |
| 4 | ADR-004 API設計詳細 | 未作成 | Phase1 | エンドポイント/エラーコード/スキーマ | ADR-002,003 |
| 5 | ADR-005 冪等性設計 | 未作成 | Phase1 | operation_id/保存先/TTL | ADR-003,004 |
| 6 | ADR-006 並行制御と整合性 | 未作成 | Phase1 | ロック戦略/分離レベル/ホットSKU | ADR-003 |
| 7 | ADR-007 監査ログと補償 | 未作成 | Phase1 | ledger設計/補償紐付け/初期データ | ADR-003,005 |
| 8 | ADR-008 可観測性 | 未作成 | Phase2 | メトリクス/トレーシング/アラート | ADR-004 |
| 9 | ADR-009 セキュリティ（認証・認可設計） | 検討中 | Phase1/2 | 認証/認可/JWT/RBAC/Redis/レート制限 | ADR-001,004 |
| 10 | ADR-010 実行基盤とデプロイ | 未作成 | Phase2 | K8s vs ECS/マイグレーション/リトライ | ADR-001 |
| 11 | ADR-011 分散トランザクション統合 | 未作成 | Phase3 | Seata連携/フェーズ移行条件 | ALL |
| 12 | ADR-012 テスト戦略 | 未作成 | Phase2 | 競合テスト/負荷試験/プロパティテスト | ADR-005,006 |

---

## 詳細

### ADR-001 技術スタック選定（承認済み）

- 言語: Rust + Tokio（非同期ランタイム）
- Webフレームワーク: Axum
- データベース: MySQL 8.0 (InnoDB)
- ORM: SeaORM
- 並行制御: 悲観ロック (`SELECT ... FOR UPDATE`)
- 可観測性: `tracing` クレート
- デプロイ: Docker + Kubernetes/ECS

### ADR-002 Rustアプリフォルダ構成

- ディレクトリ構造（レイヤードアーキテクチャ）
- モジュール分割方針
- 依存方向の制約（api → service → repository）
- SeaORMエンティティの配置

### ADR-003 在庫データモデル

- available のみ or on_hand/reserved 分離
- 予約在庫導入時の拡張方針
- 補償（Increase）の上限/過剰補償防止

### ADR-004 API設計詳細

- エンドポイント/メソッド/JSONスキーマ
- バージョニング方式（URL prefix `/v1/` 推奨）
- 複数SKU一括操作の要否
- エラー分類とHTTPコード
- 入力検証ルール
- Read Consistency（読み取り整合性）

### ADR-005 冪等性設計 (未レビュー)

- operation_idのスコープ（操作種別/sku_id含むか）
- 同一operation_idで入力不一致時の扱い
- 文字種/長さ制約（UUID推奨）
- DBテーブル設計（ユニーク制約、TTL、クリーンアップ）
- 既処理時のレスポンス再現方法

### ADR-006 並行制御と整合性 (未レビュー)

- 悲観ロック/楽観ロック/原子UPDATE の比較（ADR-001で悲観ロック決定済み）
- ホットSKU対策（分割/キュー/シャーディング）
- 売り越しゼロの必須/許容不整合の明文化
- トランザクション分離レベル（REPEATABLE READ等）

### ADR-007 監査ログと補償  (未レビュー)

- 監査ログの粒度（before/after qty、理由、operation_id）
- 保持期間、機密情報の扱い
- 補償が参照する元減算の持ち方（decrease_operation_id）
- 二重補償防止
- 初期在庫投入方法（SQL/管理API）
- 将来のWMS/基幹同期方式

### ADR-008 可観測性

- 必須メトリクス（成功率、在庫不足率、競合、レイテンシ）
- 相関ID（operation_id）のログ出力方針
- アラート条件/SLO紐付け
- 出力先（Prometheus/OTLP）とサンプリング

### ADR-009 セキュリティ（認証・認可設計）

- JWT Bearer Token認証（RS256非対称鍵方式、Phase 1から商用グレード）
- RBAC（ADMIN/OPERATOR/VIEWER/SERVICE）
- Redis: トークンブラックリスト（即時失効）、分散レート制限
- M2M（サービス間）静的JWT認証、鍵ローテーションによる緊急失効
- Refresh Token Rotation（30秒Grace Period）
- Phase 2: Fail-Closed Redis、JWKS連携、ec-demo Claims マッピング
- 信頼境界とGateway責務

### ADR-010 実行基盤とデプロイ

- Kubernetes vs ECS の決定
- MySQL運用（ローカル/CI環境、DDLマイグレーション）
- タイムアウト/リトライ/サーキットブレーカー

### ADR-011 分散トランザクション統合

- フェーズ設計（独立→ec-demo統合）
- Seata連携方式（AT/TCC/Saga）
- XID受け渡し方法
- Phase 1→2 の切替条件

### ADR-012 テスト戦略

- 競合・冪等性の再現テスト
- プロパティテスト要否
- 負荷試験条件（ピークRPS、ホットSKU比率）

---

## adr-todo.md との対応表

| adr-todo 項目 | 統合先ADR |
|--------------|-----------|
| §1 スコープ/統合計画 | ADR-011 |
| §2 分散トランザクション連携 | ADR-011 |
| §3 冪等性 | ADR-005 |
| §4 在庫データモデル | ADR-003 |
| §5 並行制御/整合性 | ADR-006 |
| §6 API設計 | ADR-004 |
| §7 監査ログ/台帳 | ADR-007 |
| §7.2 補償の厳密性 | ADR-007 |
| §7.5 初期データ/同期 | ADR-007 |
| §8 可観測性 | ADR-008 |
| §9 セキュリティ | ADR-009 |
| §10 永続化/運用 | ADR-010 |
| §11 テスト/検証 | ADR-012 |
| §12 実行基盤/デプロイ | ADR-010 |
| §13 分散トランザクション統合条件 | ADR-011 |
