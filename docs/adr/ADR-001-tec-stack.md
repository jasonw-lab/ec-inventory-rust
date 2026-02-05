# ADR-001 技術スタックおよびアーキテクチャ選定

## メタデータ
- **ステータス:** 承認済み
- **日付:** 2026-02-02
- **決定者:** アーキテクチャチーム
- **タグ:** Rust, Microservices, MySQL, Axum

## コンテキスト
「ec-demo」の在庫管理モジュール（Inventory Service）を、高負荷時のパフォーマンス改善とインフラコスト削減のために Rust で再構築するプロジェクトである。
既存システムは Java/Spring ベースで構築されており、他サービス（Order, Payment）との整合性を保ちつつ、単独での高性能な在庫引き当て処理能力（P99 200ms以内、500 RPS）が求められる。

## アーキテクチャ概要

### レイヤードアーキテクチャ
関心事の分離とテスト容易性を確保するため、以下のレイヤードアーキテクチャを採用する。

```mermaid
graph TD
    Presentation[Presentation Layer (Axum Handlers)] --> Application[Application Layer (Use Cases / Services)]
    Application --> Domain[Domain Layer (Inventory Logic)]
    Application --> Infrastructure[Infrastructure Layer (Repository / External)]
    Infrastructure --> DB[(MySQL)]
```

## 決定事項

### 1. 言語・ランタイム: Rust + Tokio
- **決定:** Rust言語と非同期ランタイム Tokio を採用する。
- **理由:** GCなしの決定論的パフォーマンスと、Tokioエコシステムの成熟度。
- **検討した代替案:** Java (メモリ消費大), Go (型システムの表現力不足)。

### 2. Webフレームワーク: Axum
- **決定:** Axum を採用する。
- **理由:** Tokioとの完全な統合、`tower` ミドルウェアの活用、型安全性。
- **検討した代替案:** Actix-web (Actorモデルの独自性), Rocket (開発サイクルの懸念)。

### 3. データベース: MySQL 8.0 (InnoDB)
- **決定:** MySQL 8.0 (InnoDB) を採用する。
- **理由:** 既存資産との親和性、強力な行ロック機能。
- **検討した代替案:** PostgreSQL, NoSQL (ACID特性重視のため不採用)。

### 4. ORM: SeaORM
- **決定:** SeaORM を採用する。
- **理由:** 非同期対応、型安全なクエリ、マイグレーション機能の充実。
- **検討した代替案:** sqlx (動的クエリ構築の複雑さ回避のためSeaORMを採用。必要に応じてsqlxの機能も利用可能)。

### 5. 並行制御・排他制御戦略
- **決定:** **悲観ロック (Pessimistic Locking)** を採用する。
- **詳細:**
  - 分離レベル: **REPEATABLE READ** (InnoDBデフォルト)。
  - ロック方式: `SELECT ... FOR UPDATE` を使用し、在庫レコードを排他的にロックして判定・更新を行う。
  - ホットSKU対策: Phase 1では行ロックのみとする。負荷試験でボトルネックとなる場合は、最適化オプションとして「原子UPDATE (`UPDATE ... WHERE quantity >= ?`)」の導入を検討する。

### 6. APIインターフェース・冪等性
- **決定:** REST API (JSON) を採用し、冪等性キーとして `operation_id` を利用する。
- **詳細:**
  - **冪等性:** クライアント生成の `operation_id` (UUID推奨, ASCII 1-128文字) をキーとして、処理結果を永続化・重複排除する。仕様詳細は `docs/design/requirements.md` に準拠する。

### 7. Observability (可観測性)
- **決定:**
  - **Tracing:** `tracing` + `tracing-subscriber` (OpenTelemetry/JSON形式)。
  - **Metrics:** `axum-prometheus` を採用し、Prometheus形式のエンドポイント (`/metrics`) を公開する。
- **理由:** Rustエコシステムの標準であり、ケーパビリティが十分であるため。

### 8. デプロイメント・実行環境
- **決定:** **Kubernetes** を標準デプロイ環境とする。
- **詳細:**
  - 開発環境: Docker Compose。
  - 要件: ヘルスチェック (`/health`), グレースフルシャットダウンの実装。

## 移行戦略 (Seata連携)

### Phase 1: 独立稼働 (MVP)
- **構成:** Inventory Service単独で動作。
- **整合性:** 単一DBトランザクションで完結。Seataライブラリは組み込まない。
- **目的:** Rustによる高性能在庫コアの実証。

### Phase 2: 分散トランザクション統合
- **トリガー:** 注文サービス等からの統合要件確定時 (ADR-011で詳細化)。
- **構成:** Seata Client (Rust SDK等) を組み込み、Sagaモードに参加。`xid` をコンテキストとして受け取る。

## 影響・リスク
- **学習コスト:** 所有権・非同期処理 (`async/await`) の習熟が必要。
- **ブロッキング操作:** Tokio上でのブロッキングI/O禁止の徹底 (`spawn_blocking` 利用)。

## 検証計画
1. **負荷試験:** k6 を用い、500 RPS / 200同時接続でのレイテンシ計測。
2. **競合試験:** 同一SKUへの大量並行リクエストを行い、売り越し（マイナス在庫）が発生しないことを検証する。