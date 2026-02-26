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

## Docker Compose起動（ミドルウェアは別compose）

```bash
# 1) 別プロジェクト側のミドルウェアを先に起動
docker compose -f /Users/wangjw/Dev/Git/ross-dev2024/mall-retail/apps/backend/docker/docker-compose-env.yml up -d

# 2) inventory-service のみ起動
cd apps/inventory-service
docker compose -f docker-compose-app.yml up -d --build
```

## ビルド

```bash
cargo build --release
```

## テスト

```bash
# ユニットテストのみ（サーバー起動不要）
cargo test --lib

# 参考: `cargo test` は integration tests（apps/inventory-service/tests のE2E）も実行するため、
# Inventory Service が起動していないと Connection refused で失敗します。
```

### E2Eテスト（HTTPで実APIを叩く）

E2Eテストは、**起動中のInventory Service** に対してHTTPリクエストを送って検証します。

```bash
cd apps/inventory-service

# 初回のみ: JWT鍵生成（/auth系の初期化で必要）
mkdir -p keys
openssl genrsa -out keys/private.pem 2048
openssl rsa -in keys/private.pem -pubout -out keys/public.pem

# サービス起動（.envは自動で読み込み）
cargo run

# 別ターミナルでE2E実行（SERVER__PORTに合わせてURLを指定）
E2E_BASE_URL=http://127.0.0.1:8080 cargo test --tests -- --test-threads=1
```

詳細は `docs/test/e2e-testing.md` を参照してください。

## 環境変数

| 変数名 | デフォルト値 | 説明 |
|--------|-------------|------|
| DATABASE__URL | - | MySQLデータベース接続URL（必須） |
| SERVER__HOST | 0.0.0.0 | サーバーバインドアドレス |
| SERVER__PORT | 8080 | サーバーポート |
| LOGGING__LEVEL | info | ログレベル |
| LOGGING__FORMAT | json | ログフォーマット（json/text） |
| IDEMPOTENCY__TTL_DAYS | 7 | 冪等性レコード保持期間（日数） |
| REDIS__URL | redis://127.0.0.1:6379/0 | Redis接続URL（任意。接続できない場合はインメモリにフォールバック） |
| JWT__PRIVATE_KEY_PATH | ./keys/private.pem | RSA秘密鍵（PEM）パス（必須） |
| JWT__PUBLIC_KEY_PATH | ./keys/public.pem | RSA公開鍵（PEM）パス（必須） |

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
