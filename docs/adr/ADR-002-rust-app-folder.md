# ADR-002: Rustアプリケーションフォルダ構成

| 項目 | 内容 |
|------|------|
| ステータス | 提案 |
| 決定日 | - |
| 更新日 | 2026-02-04 |
| 関連ADR | ADR-001 技術スタック選定 |

---

## コンテキスト

在庫管理サービスをRust + Axum + SeaORMで実装するにあたり、プロジェクトのディレクトリ構成とモジュール分割方針を決定する必要がある。

### 要求事項

1. **レイヤー分離**: ビジネスロジックとインフラストラクチャの分離
2. **テスト容易性**: 各レイヤーの単体テストが容易な構造
3. **拡張性**: 将来の機能追加に対応可能
4. **チーム開発**: 複数開発者が並行作業しやすい構造

---

## 決定

以下のディレクトリ構成を採用する。

### フォルダ構成

```
apps/inventory-service/
├── Cargo.toml
├── src/
│   ├── main.rs                 # エントリーポイント
│   ├── lib.rs                  # クレートルート
│   │
│   ├── config/                 # 設定管理
│   │   ├── mod.rs
│   │   └── settings.rs         # 環境変数/設定ファイル読込
│   │
│   ├── api/                    # HTTPレイヤー（Axum）
│   │   ├── mod.rs
│   │   ├── routes.rs           # ルーティング定義
│   │   ├── handlers/           # リクエストハンドラ
│   │   │   ├── mod.rs
│   │   │   ├── decrease.rs     # 在庫減算
│   │   │   ├── compensate.rs   # 在庫補償
│   │   │   └── query.rs        # 在庫照会
│   │   ├── dto/                # リクエスト/レスポンス型
│   │   │   ├── mod.rs
│   │   │   ├── request.rs
│   │   │   └── response.rs
│   │   ├── error.rs            # APIエラー型・変換
│   │   └── middleware/         # ミドルウェア
│   │       ├── mod.rs
│   │       └── tracing.rs      # リクエストトレーシング
│   │
│   ├── domain/                 # ドメインロジック（Pure Rust）
│   │   ├── mod.rs
│   │   ├── inventory.rs        # 在庫エンティティ/値オブジェクト
│   │   ├── ledger.rs           # 台帳エンティティ
│   │   ├── idempotency.rs      # 冪等性キー
│   │   └── error.rs            # ドメインエラー
│   │
│   ├── service/                # ユースケース/アプリケーションサービス
│   │   ├── mod.rs
│   │   ├── inventory_service.rs    # 在庫操作ユースケース
│   │   ├── idempotency_service.rs  # 冪等性チェック
│   │   └── traits.rs               # サービストレイト（DI用）
│   │
│   ├── repository/             # データアクセス（SeaORM）
│   │   ├── mod.rs
│   │   ├── inventory_repo.rs   # 在庫リポジトリ
│   │   ├── ledger_repo.rs      # 台帳リポジトリ
│   │   ├── idempotency_repo.rs # 冪等性レコードリポジトリ
│   │   └── traits.rs           # リポジトリトレイト（DI用）
│   │
│   ├── infrastructure/         # 外部依存（DB接続、トレーシング等）
│   │   ├── mod.rs
│   │   ├── database.rs         # コネクションプール
│   │   └── tracing.rs          # ログ/トレース初期化
│   │
│   └── entity/                 # SeaORM生成エンティティ
│       ├── mod.rs
│       ├── inventory_stocks.rs
│       ├── idempotency_records.rs
│       └── inventory_ledger.rs
│
├── tests/                      # 統合テスト
│   ├── common/
│   │   └── mod.rs              # テストユーティリティ
│   ├── api_tests.rs            # APIエンドポイントテスト
│   └── service_tests.rs        # サービス層テスト
│
├── migrations/                 # DBマイグレーション
│   └── ...
│
└── docker/
    ├── Dockerfile
    └── docker-compose.yml      # ローカル開発用
```

---

## レイヤー構成と依存関係

```
┌─────────────────────────────────────────────────────────────┐
│                         main.rs                             │
│                    (アプリケーション起動)                    │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      api/ (HTTP層)                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐         │
│  │  handlers/  │  │    dto/     │  │   error.rs  │         │
│  └─────────────┘  └─────────────┘  └─────────────┘         │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    service/ (ユースケース層)                 │
│  ┌───────────────────────┐  ┌───────────────────────┐       │
│  │  inventory_service.rs │  │ idempotency_service.rs│       │
│  └───────────────────────┘  └───────────────────────┘       │
└─────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
┌─────────────────┐  ┌─────────────┐  ┌─────────────────────┐
│    domain/      │  │ repository/ │  │   infrastructure/   │
│  (ビジネス      │  │ (データ     │  │   (外部依存)        │
│   ロジック)     │  │  アクセス)  │  │                     │
└─────────────────┘  └─────────────┘  └─────────────────────┘
        │                    │
        │                    ▼
        │            ┌─────────────┐
        │            │   entity/   │
        │            │ (SeaORM)    │
        │            └─────────────┘
        │                    │
        └────────────────────┘
                    ※参照のみ（依存なし）
```

### 依存方向のルール

| レイヤー | 依存可能 | 依存不可 |
|---------|---------|---------|
| api | service, domain, dto | repository, entity |
| service | domain, repository(trait), infrastructure | api, entity直接 |
| repository | domain, entity, infrastructure | api, service |
| domain | なし（Pure Rust） | 全て |
| entity | SeaORMのみ | 全て |

---

## 各モジュールの責務

### config/

- 環境変数の読み込み（`envy` or `config` crate）
- 設定値の型定義とバリデーション

```rust
// config/settings.rs
pub struct Settings {
    pub database_url: String,
    pub server_port: u16,
    pub log_level: String,
    pub idempotency_ttl_days: u32,
}
```

### api/

- HTTPリクエストの受付・レスポンス返却
- 入力バリデーション（DTOレベル）
- エラーのHTTPステータスコードへの変換
- リクエストトレーシング

### domain/

- ビジネスルールの表現（Pure Rust、外部依存なし）
- エンティティ・値オブジェクトの定義
- ドメインエラーの定義

```rust
// domain/inventory.rs
pub struct SkuId(u64);
pub struct Quantity(i32);

impl Quantity {
    pub fn new(value: i32) -> Result<Self, DomainError> {
        if value <= 0 {
            return Err(DomainError::InvalidQuantity);
        }
        Ok(Self(value))
    }
}
```

### service/

- ユースケースの実装（トランザクション境界）
- リポジトリの協調
- 冪等性チェックの呼び出し

```rust
// service/inventory_service.rs
pub struct InventoryService<R: InventoryRepository, I: IdempotencyRepository> {
    inventory_repo: R,
    idempotency_repo: I,
}

impl<R, I> InventoryService<R, I>
where
    R: InventoryRepository,
    I: IdempotencyRepository,
{
    pub async fn decrease(&self, cmd: DecreaseCommand) -> Result<DecreaseResult, ServiceError> {
        // 1. 冪等性チェック
        // 2. 在庫取得（FOR UPDATE）
        // 3. 在庫減算
        // 4. 台帳記録
        // 5. 冪等性レコード保存
    }
}
```

### repository/

- データアクセスの抽象化（トレイト定義）
- SeaORMを使った具体実装
- トランザクション管理

```rust
// repository/traits.rs
#[async_trait]
pub trait InventoryRepository: Send + Sync {
    async fn find_by_sku_id_for_update(&self, sku_id: SkuId) -> Result<Option<Stock>, RepoError>;
    async fn update_quantity(&self, sku_id: SkuId, new_qty: Quantity) -> Result<(), RepoError>;
}
```

### entity/

- SeaORM CLI で自動生成
- 手動編集は避ける（再生成時に上書きされる）

```bash
# エンティティ生成コマンド
sea-orm-cli generate entity \
  -u mysql://user:pass@localhost/inventory \
  -o src/entity
```

---

## テスト戦略

| レイヤー | テスト種別 | モック対象 |
|---------|-----------|-----------|
| domain | ユニットテスト | なし（Pure Rust） |
| service | ユニットテスト | repository（トレイト） |
| repository | 統合テスト | 実DB（テストコンテナ） |
| api | 統合テスト | 実DB or モックサービス |

### テストディレクトリ構成

```
tests/
├── common/
│   └── mod.rs           # テストユーティリティ、DB接続ヘルパー
├── api_tests.rs         # エンドポイントのE2Eテスト
├── service_tests.rs     # サービス層のユニットテスト
└── fixtures/
    └── test_data.sql    # テストデータ
```

---

## 将来の拡張

### Cargo Workspace への移行

複数クレートに分割する場合：

```
ec-inventory-rust/
├── Cargo.toml           # Workspace定義
├── apps/
│   └── inventory-service/
│       └── Cargo.toml   # [[bin]]
├── libs/
│   ├── domain/
│   │   └── Cargo.toml   # 共通ドメイン
│   └── common/
│       └── Cargo.toml   # 共通ユーティリティ
```

**移行条件**:
- 他サービスとドメインモデルを共有する場合
- ビルド時間短縮が必要な場合

---

## 代替案

### 代替案1: フラット構成

```
src/
├── main.rs
├── handlers.rs
├── models.rs
├── db.rs
└── ...
```

**却下理由**: スケーラビリティ不足、責務の混在

### 代替案2: DDD風の集約単位

```
src/
├── inventory/
│   ├── domain.rs
│   ├── service.rs
│   ├── repository.rs
│   └── handler.rs
└── ...
```

**却下理由**: 在庫管理は単一ドメインのため過剰設計

---

## 結果

- **レイヤードアーキテクチャ**により責務が明確化
- **依存方向の制約**によりテスト容易性を確保
- **トレイトによるDI**で柔軟なテスト・拡張が可能
- 将来のWorkspace移行パスを確保

---

## 参考資料

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [SeaORM Documentation](https://www.sea-ql.org/SeaORM/)
- [Axum Examples](https://github.com/tokio-rs/axum/tree/main/examples)
