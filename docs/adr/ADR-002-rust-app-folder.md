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

### モジュール構成方針（リファクタリング）

本プロジェクトでは、保守性・可読性・拡張性を最優先し、以下のモジュール構成ルールを採用する。

#### 基本原則

1. **`mod.rs` を使用しない**
   - Rust 2018+ edition の機能を活用し、`mod.rs` による旧式の構成を廃止する
   - すべてのモジュールは `xxx.rs + xxx/` 構成に統一する

2. **`xxx.rs + xxx/` 構成の徹底**
   - モジュール名と同名の `.rs` ファイルがモジュールの公開API（facade）となる
   - 実装詳細は必ず同名のサブディレクトリ `xxx/` 配下に配置する
   - 例: `repository.rs` + `repository/` ディレクトリ

3. **責務の明確な分離**
   - `xxx.rs`: モジュールの公開API定義のみ（facade層）
     - `pub mod ...` 宣言（サブモジュールの公開）
     - `pub use ...` による re-export（外部向けAPIの整理）
     - 外部から利用される型・関数のみを公開
   - `xxx/`: 実装詳細の配置
     - entity / service / repository / usecase / infra などの具体実装
     - 原則として `pub(crate)` または非公開
     - 外部に公開する必要がある型のみ、facade（`xxx.rs`）経由で re-export

4. **公開範囲の最小化**
   - デフォルトは `pub(crate)` または非公開
   - `pub` は facade に集約し、必要最小限に留める
   - 内部実装の変更が外部に影響しない構造を維持

#### 構造ルール

```
モジュール構成パターン:

src/
├── repository.rs          # Repository モジュールの facade
├── repository/            # Repository の実装詳細
│   ├── inventory_repo.rs  # 在庫リポジトリ実装 (pub(crate))
│   ├── ledger_repo.rs     # 台帳リポジトリ実装 (pub(crate))
│   ├── idempotency_repo.rs # 冪等性リポジトリ実装 (pub(crate))
│   └── traits.rs          # リポジトリトレイト (pub via facade)
├── service.rs             # Service モジュールの facade
├── service/               # Service の実装詳細
│   ├── inventory_service.rs  # 在庫サービス実装 (pub(crate))
│   ├── idempotency.rs        # 冪等性ヘルパー (pub(crate))
│   └── traits.rs             # サービストレイト (pub via facade)
└── ...
```

#### facade ファイル（`xxx.rs`）の記述例

```rust
// src/repository.rs
//! Repository layer - データアクセス抽象化

// サブモジュール宣言（実装詳細）
mod inventory_repo;
mod ledger_repo;
mod idempotency_repo;
pub mod traits;  // トレイトは公開

// 外部向け API の re-export
pub use traits::{InventoryRepository, LedgerRepository, IdempotencyRepository};
pub use inventory_repo::InventoryRepoImpl;  // 必要に応じて実装も公開

// 内部実装は pub(crate) で隠蔽し、facade 経由でのみアクセス可能にする
```

#### 設計思想

- **DDD / Clean Architecture / Hexagonal Architecture** を意識
  - ドメイン層は外部依存を持たない（Pure Rust）
  - インフラ層の詳細は抽象化（trait）経由でのみアクセス
  - 各層の責務を明確に分離

- **「読む人・レビューする人」に優しい構造**
  - ファイル名とディレクトリ名でモジュール階層が一目瞭然
  - facade ファイルを見れば、モジュールの公開APIが即座に把握できる
  - 実装詳細は対応するディレクトリ内に集約され、探索が容易

- **将来の拡張に強い構成**
  - 新しいサブモジュール追加時も、facade の `pub mod` と `pub use` を更新するだけ
  - 内部実装の変更が外部に波及しない
  - モジュールが増えても構造が破綻しない

#### リファクタリング実施内容

1. 既存の `mod.rs` をすべて廃止
2. 対応する `xxx.rs` を新規作成（facade として機能）
3. モジュール階層を責務が分かる構造に整理
4. `use` / `pub use` / パスをすべて修正
5. 既存の外部API（呼び出し側コード）の変更は最小限に抑える
6. コンパイルが通る状態を維持しながら段階的に移行

### フォルダ構成

**注意**: 以下の構成は `xxx.rs + xxx/` パターンを採用し、`mod.rs` は使用しない。

```
apps/inventory-service/
├── Cargo.toml
├── src/
│   ├── main.rs                 # エントリーポイント
│   ├── lib.rs                  # クレートルート
│   │
│   ├── config.rs               # 設定管理モジュール facade
│   ├── config/                 # 設定管理実装
│   │   └── settings.rs         # 環境変数/設定ファイル読込 (pub(crate))
│   │
│   ├── api.rs                  # HTTPレイヤー facade
│   ├── api/                    # HTTPレイヤー実装（Axum）
│   │   ├── routes.rs           # ルーティング定義 (pub(crate))
│   │   ├── error.rs            # APIエラー型・変換 (IntoResponse) (pub via facade)
│   │   ├── handlers.rs         # ハンドラモジュール facade
│   │   ├── handlers/           # リクエストハンドラ実装
│   │   │   ├── decrease.rs     # 在庫減算 (pub(crate))
│   │   │   ├── compensate.rs   # 在庫補償 (pub(crate))
│   │   │   └── query.rs        # 在庫照会 (pub(crate))
│   │   ├── dto.rs              # DTOモジュール facade
│   │   ├── dto/                # リクエスト/レスポンス型実装
│   │   │   ├── request.rs      # リクエストDTO (pub via facade)
│   │   │   └── response.rs     # レスポンスDTO (pub via facade)
│   │   ├── middleware.rs       # ミドルウェアモジュール facade
│   │   └── middleware/         # ミドルウェア実装
│   │       └── tracing.rs      # リクエストトレーシング (pub(crate))
│   │
│   ├── domain.rs               # ドメインロジック facade
│   ├── domain/                 # ドメインロジック実装（Pure Rust）
│   │   ├── inventory.rs        # 在庫エンティティ/値オブジェクト (pub via facade)
│   │   ├── ledger.rs           # 台帳エンティティ (pub via facade)
│   │   ├── idempotency.rs      # 冪等性モデル (pub via facade)
│   │   └── error.rs            # ドメインエラー (pub via facade)
│   │
│   ├── service.rs              # サービス層 facade
│   ├── service/                # ユースケース/アプリケーションサービス実装
│   │   ├── inventory_service.rs    # 在庫操作ユースケース (pub(crate))
│   │   ├── idempotency.rs          # 冪等性チェックヘルパー (pub(crate))
│   │   └── traits.rs               # サービストレイト (pub via facade)
│   │
│   ├── repository.rs           # リポジトリ層 facade
│   ├── repository/             # データアクセス実装（SeaORM）
│   │   ├── inventory_repo.rs   # 在庫リポジトリ実装 (pub(crate))
│   │   ├── ledger_repo.rs      # 台帳リポジトリ実装 (pub(crate))
│   │   ├── idempotency_repo.rs # 冪等性リポジトリ実装 (pub(crate))
│   │   └── traits.rs           # リポジトリトレイト (pub via facade)
│   │
│   ├── infrastructure.rs       # インフラ層 facade
│   └── infrastructure/         # 外部依存実装（DB接続、Persistence等）
│       ├── persistence.rs      # Persistence モジュール facade
│       ├── persistence/        # Persistence 実装
│       │   ├── database.rs     # コネクションプール (pub via facade)
│       │   ├── entity.rs       # Entity モジュール facade
│       │   └── entity/         # SeaORM生成エンティティ (infra層扱い)
│       │       ├── inventory_items.rs      # (pub(crate))
│       │       ├── operation_idempotency.rs # (pub(crate))
│       │       └── inventory_ledger.rs     # (pub(crate))
│       └── tracing.rs          # ログ/トレース初期化 (pub via facade)
│
├── tests/                      # 統合テスト (E2E)
│   ├── common.rs               # テストユーティリティ facade
│   ├── common/                 # テストユーティリティ実装
│   │   └── helpers.rs          # テストヘルパー関数
│   ├── api_tests.rs            # APIエンドポイントテスト
│   └── fixtures/               # テストデータ
├── migrations/                 # DBマイグレーション
│   └── ...
└── docker/
    ├── Dockerfile
    └── docker-compose.yml
```

**構成の要点**:
- 各モジュールは `xxx.rs` (facade) + `xxx/` (実装) のペアで構成
- `lib.rs` で各 facade ファイルを `pub mod xxx;` で宣言
- facade ファイル内で `pub use` により外部APIを整理
- 実装詳細は `pub(crate)` で隠蔽し、必要なもののみ facade 経由で公開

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
