# E2Eテストガイド

## 概要

Inventory Service の E2E (End-to-End) テストは、実際のAPIエンドポイントに対してHTTPリクエストを送信し、レスポンスを検証します。

### 使用ライブラリ

| ライブラリ | 用途 |
|-----------|------|
| `reqwest` | HTTPクライアント |
| `insta` | スナップショットテスト |
| `tokio` | 非同期ランタイム |

## テストファイル構成

```
apps/inventory-service/tests/
├── e2e_health.rs       # ヘルスチェックAPI
├── e2e_inventory.rs    # 在庫操作API (/v1/inventory/*)
└── snapshots/          # instaスナップショットファイル
```

## 環境変数

| 変数名 | 説明 | デフォルト値 |
|--------|------|-------------|
| `E2E_BASE_URL` | APIのベースURL | `http://127.0.0.1:8080` |

## テスト実行方法

### 前提条件

1. サービスが起動していること（`SERVER__HOST` / `SERVER__PORT` を確認）
2. データベースにテストデータが存在すること
3. JWT鍵（RS256）が存在すること（`./keys/private.pem` / `./keys/public.pem`）

> **注意:** `apps/inventory-service/tests` は「起動中のサービスにHTTPでアクセスするE2Eテスト」です。  
> Inventory Service が起動していない状態で `cargo test` を実行すると、`Connection refused` で失敗します。  
> サーバー起動不要の確認は `cargo test --lib` を使用してください。

```sh
# JWT鍵生成（初回のみ）
cd apps/inventory-service
mkdir -p keys
openssl genrsa -out keys/private.pem 2048
openssl rsa -in keys/private.pem -pubout -out keys/public.pem

# サービス起動（.env はアプリが自動で読み込み）
cargo run
```

### テスト実行

```sh
# ヘルスチェックテストのみ
E2E_BASE_URL=http://127.0.0.1:8080 cargo test --test e2e_health

# 在庫APIテストのみ（逐次実行）
E2E_BASE_URL=http://127.0.0.1:8080 cargo test --test e2e_inventory -- --test-threads=1

# 全E2Eテスト
E2E_BASE_URL=http://127.0.0.1:8080 cargo test --tests -- --test-threads=1

# ベースURL指定
E2E_BASE_URL=http://localhost:8080 cargo test --test e2e_inventory -- --test-threads=1
```

### 環境別の例（LAN上のDBを利用）

例: MySQL / Redis が `192.168.1.199` にある場合（あなたの環境向け）

```env
# apps/inventory-service/.env
DATABASE__URL=mysql://root:123456@192.168.1.199:3307/ec_inventory
REDIS__URL=redis://192.168.1.199:6379/0
SERVER__HOST=127.0.0.1
SERVER__PORT=8090
JWT__PRIVATE_KEY_PATH=./keys/private.pem
JWT__PUBLIC_KEY_PATH=./keys/public.pem
```

```sh
cd apps/inventory-service
cargo run

E2E_BASE_URL=http://127.0.0.1:8090 cargo test --tests -- --test-threads=1
```

## `--test-threads=1` オプション

### 必要な理由

Rustのテストはデフォルトで**並列実行**されます。在庫APIテストはデータベースの状態を変更するため、並列実行すると競合が発生する可能性があります。

```
並列実行時の問題例:

テストA: SKU 1001 減算 (100 → 99)  ─┐
テストB: SKU 1001 減算 (100 → 99)  ─┼─ 同時実行 → 結果が不定
テストC: SKU 1001 照会 (期待: 98?) ─┘
```

### 使い分け

| テストファイル | 並列実行 | 理由 |
|---------------|---------|------|
| `e2e_health.rs` | 可 | 読み取りのみ、状態変更なし |
| `e2e_inventory.rs` | 不可 | DB更新あり、逐次実行が必要 |

## テストケース一覧

### e2e_health.rs

| テスト名 | エンドポイント | 検証内容 |
|---------|---------------|----------|
| `test_health_check` | GET /health | 200 OK |
| `test_readiness_check` | GET /ready | 200 OK |

### e2e_inventory.rs

#### GET /v1/inventory/{sku_id}

| テスト名 | 検証内容 |
|---------|----------|
| `test_get_inventory_success` | 正常取得、スナップショット検証 |
| `test_get_inventory_not_found` | 存在しないSKU → 404 |
| `test_get_inventory_invalid_sku_id` | 不正なSKU ID → 400/422 |

#### POST /v1/inventory/decrease

| テスト名 | 検証内容 |
|---------|----------|
| `test_decrease_inventory_success` | 正常減算、result=applied |
| `test_decrease_inventory_idempotent` | 冪等性検証、result=replayed |
| `test_decrease_inventory_insufficient_stock` | 在庫不足 → 409/422 |
| `test_decrease_inventory_sku_not_found` | SKU不存在 → 404 |
| `test_decrease_inventory_validation_error` | quantity=0 → 400/422 |
| `test_decrease_empty_operation_id` | 空のoperation_id → 400/422 |
| `test_decrease_negative_quantity` | 負の数量 → 400/422 |

#### POST /v1/inventory/compensate

| テスト名 | 検証内容 |
|---------|----------|
| `test_compensate_inventory_success` | 正常補償 |
| `test_compensate_target_not_found` | 対象操作不存在 → 404/422 |

## スナップショットテスト

### 動的フィールドのRedaction

タイムスタンプなど実行ごとに変わるフィールドはマスク処理されます。

```rust
// 例: processed_at, last_updated_at
settings.add_redaction(".processed_at", "[TIMESTAMP]");
settings.add_redaction(".operation_id", "[OPERATION_ID]");
```

### スナップショット更新

テスト失敗時にスナップショットを更新する場合:

```sh
# 対話的に確認
cargo insta review

# 全て承認
cargo insta accept
```

## トラブルシューティング

### サービスに接続できない

```
Error: Failed to send request
```

**対処:**
1. サービスが起動しているか確認
2. `E2E_BASE_URL` が正しいか確認
3. ファイアウォール設定を確認

### テストデータが存在しない

```
assertion failed: Expected 200, got 404
```

**対処:**
1. データベースにデモデータを投入
2. `docs/db/inventory_demo_data_v0.1.sql`（または `docs/db/inventory_demo_data_v0.2.sql`）を実行

### JWT鍵がない

```
Failed to read private key from ./keys/private.pem
```

**対処:**
1. `apps/inventory-service/keys/` を作成
2. `openssl genrsa ...` / `openssl rsa ...` で鍵を生成（上記参照）

### スナップショット不一致

```
Snapshot mismatch
```

**対処:**
1. 変更が意図的か確認
2. `cargo insta review` で差分を確認
3. 正しければ `cargo insta accept` で更新
