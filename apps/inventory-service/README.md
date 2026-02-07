# Inventory Service

在庫管理マイクロサービス - Rust + Axum + SeaORM + MySQL実装

## 前提条件

- Rust 1.75以上
- Docker & Docker Compose
- MySQL 8.0

## ローカル開発セットアップ

### 1. 環境変数設定

```bash
cp .env.example .env
# .envファイルを編集して必要な値を設定
```

### 2. データベース起動

```bash
docker-compose up -d mysql
```

### 3. マイグレーション実行

```bash
cd migration
cargo run -- up
```

### 4. アプリケーション起動

```bash
cargo run
```

サーバーは `http://localhost:8080` で起動します。

## エンドポイント

- `GET /health` - ヘルスチェック（Liveness probe）
- `GET /ready` - レディネスチェック（DB接続確認）

## Docker Compose起動

```bash
docker-compose up
```

## ビルド

```bash
cargo build --release
```

## テスト

```bash
cargo test
```

## 環境変数

| 変数名 | デフォルト値 | 説明 |
|--------|-------------|------|
| DATABASE__URL | - | MySQLデータベース接続URL（必須） |
| SERVER__HOST | 0.0.0.0 | サーバーバインドアドレス |
| SERVER__PORT | 8080 | サーバーポート |
| LOGGING__LEVEL | info | ログレベル |
| LOGGING__FORMAT | json | ログフォーマット（json/text） |
| IDEMPOTENCY__TTL_DAYS | 7 | 冪等性レコード保持期間（日数） |

## プロジェクト構造

```
src/
├── api/           # HTTPレイヤー（Axum）
├── domain/        # ドメインロジック
├── service/       # ユースケース層
├── repository/    # データアクセス層
├── infrastructure/# 外部依存
└── config/        # 設定管理
```

## 参照

- [要件定義](../../docs/design/requirements.md)
- [ADR-001: 技術スタック](../../docs/adr/ADR-001-tec-stack.md)
- [ADR-002: フォルダ構成](../../docs/adr/ADR-002-rust-app-folder.md)
- [ADR-003: データモデル](../../docs/adr/ADR-003-inventory-data-model.md)
