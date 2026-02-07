# ADR-002: Rustアプリケーションフォルダ構成

| 項目 | 内容 |
|------|------|
| ステータス | 承認済み |
| 決定日 | - |
| 更新日 | 2026-02-05 |
| 関連ADR | ADR-001 技術スタック選定, ADR-003, ADR-005 |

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
│   │   ├── error.rs            # APIエラー型・変換 (IntoResponse)
│   │   └── middleware/         # ミドルウェア
│   │       ├── mod.rs
│   │       └── tracing.rs      # リクエストトレーシング
│   │
│   ├── domain/                 # ドメインロジック（Pure Rust）
│   │   ├── mod.rs
│   │   ├── inventory.rs        # 在庫エンティティ/値オブジェクト
│   │   ├── ledger.rs           # 台帳エンティティ
│   │   ├── idempotency.rs      # 冪等性モデル
│   │   └── error.rs            # ドメインエラー
│   │
│   ├── service/                # ユースケース/アプリケーションサービス
│   │   ├── mod.rs
│   │   ├── inventory_service.rs    # 在庫操作ユースケース（トランザクション管理）
│   │   ├── idempotency.rs          # 冪等性チェックヘルパー
│   │   └── traits.rs               # サービストレイト（DI用）
│   │
│   ├── repository/             # データアクセス（SeaORM）
│   │   ├── mod.rs
│   │   ├── inventory_repo.rs   # 在庫リポジトリ実装 (pub(crate))
│   │   ├── ledger_repo.rs      # 台帳リポジトリ実装 (pub(crate))
│   │   ├── idempotency_repo.rs # 冪等性リポジトリ実装 (pub(crate))
│   │   └── traits.rs           # リポジトリトレイト（pub）
│   │
│   └── infrastructure/         # 外部依存（DB接続、Persistence等）
│       ├── mod.rs
│       ├── persistence/
│       │   ├── database.rs     # コネクションプール
│       │   └── entity/         # SeaORM生成エンティティ (infra層扱い)
│       │       ├── mod.rs
│       │       ├── inventory_items.rs
│       │       ├── operation_idempotency.rs
│       │       └── inventory_ledger.rs
│       └── tracing.rs          # ログ/トレース初期化
│
├── tests/                      # 統合テスト (E2E)
│   ├── common/
│   │   └── mod.rs              # テストユーティリティ
│   ├── api_tests.rs            # APIエンドポイントテスト
│   └── fixtures/               # テストデータ
├── migrations/                 # DBマイグレーション
│   └── ...
└── docker/
    ├── Dockerfile
    └── docker-compose.yml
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
│  DTO -> Domain/Command 変換                                 │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    service/ (ユースケース層)                 │
│  トランザクション管理・冪等性チェック                          │
└─────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
┌─────────────────┐  ┌─────────────┐  ┌─────────────────────┐
│    domain/      │  │ repository/ │  │   infrastructure/   │
│  (ビジネス      │  │ (Trait公開) │  │   (外部依存)        │
│   ロジック)     │  │             │  │   persistence/usage │
└─────────────────┘  └─────────────┘  └─────────────────────┘
        │                    │ (impl)
        │                    ▼
        │            ┌─────────────┐
        │            │ infra/entity│
        │            │ (SeaORM)    │
        │            └─────────────┘
        │                    │
        └────────────────────┘
                    ※参照のみ（依存なし）、変換はRepoで行う
```

### 依存方向のルール

| レイヤー | 依存可能 | 依存不可 |
|---------|---------|---------|
| api | service, domain, dto | repository, entity, infrastructure |
| service | domain, repository(trait), infrastructure | api, entity直接 |
| repository | domain, infrastructure(entity) | api, service |
| domain | なし（Pure Rust） | 全て |
| infrastructure | sea-orm, external libs | service, api |

---

## 各モジュールの責務詳細

### エラーハンドリング
`thiserror` を使用し、エラー変換チェーンを構築する。
`DomainError` -> `ServiceError` -> `ApiError`

- **api/error.rs**: `IntoResponse` を実装し、ステータスコードへのマッピングを行う。

### トランザクション管理
Service層が責務を持つ。Repositoryにはトランザクション参照 (`&DatabaseTransaction`) を渡す。

```rust
// service/inventory_service.rs
pub async fn decrease(&self, cmd: DecreaseCmd) -> Result<DecreaseResult, ServiceError> {
    let txn = self.db.begin().await?;
    self.inventory_repo.find_for_update(&txn, cmd.sku_id).await?; // txnを渡す
    // ...
    txn.commit().await?;
}
```

### インフラ層 (infrastructure)
将来の拡張を見据え、以下のサブモジュール配置を想定する。
- `persistence/`: DB関連 (SeaORM Entity含む)
- `messaging/`: 非同期メッセージング (Kafka/Seata等)
- `cache/`: Redisキャッシュ等

### モジュール可視性 (Visibility)
- **public**: `domain`, `service` (usecase), `repository::traits`
- **private (pub(crate))**: `repository::impl` (詳細は隠蔽), `infrastructure::entity`

### テスト戦略

| レイヤー | テスト種別 | 配置場所 | 備考 |
|---------|-----------|---------|------|
| domain | ユニットテスト | `src/domain/**/mod.rs` | Pure Rust、高速 |
| service | ユニットテスト | `src/service/**/mod.rs` | RepoをMock化 |
| repository | 統合テスト | `tests/repository_tests.rs` | 実DB + TestContainers |
| api | E2Eテスト | `tests/api_tests.rs` | 実DB + HTTP Request |

**テストデータ:** `migrations` でスキーマ適用後、`tests/fixtures/*.sql` をロードしてテスト毎にクリーンな状態を作る。
