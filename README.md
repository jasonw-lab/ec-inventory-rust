# ec-inventory-rust

在庫管理マイクロサービス（Rust実装）

## 概要

「ec-demo」向けの高性能在庫管理サービス。SKU単位の在庫引き当て・補償・照会機能を提供します。

### 主な特徴

- **高性能**: P99レイテンシ 200ms以内、500 RPS対応
- **整合性**: 悲観ロックによる売り越し防止
- **冪等性**: operation_idによる重複排除（7日間保証）
- **監査**: 全在庫変動の追跡ログ

## 技術スタック

| 要素 | 技術 | バージョン |
|------|------|-----------|
| 言語 | Rust | - |
| Webフレームワーク | Axum | - |
| ORM | SeaORM | - |
| データベース | **MySQL** | **8.0+** |
| ストレージエンジン | InnoDB | - |
| 非同期ランタイム | Tokio | - |

## ドキュメント

### 要件・設計
- [要件定義書](docs/design/requirements.md)
- [UI設計](docs/design/ui-design.md)

### ADR（技術選定記録）
- [ADR-001: 技術スタック選定](docs/adr/ADR-001-tec-stack.md)
- [ADR-002: Rustアプリケーション構成](docs/adr/ADR-002-rust-app-folder.md)
- [ADR-003: 在庫データモデル設計](docs/adr/ADR-003-inventory-data-model.md)
- [ADR-004: API設計](docs/adr/ADR-004-api-design.md)
- [ADR一覧](docs/adr/ADR-list.md)

### データベース
- [スキーマDDL](docs/db/inventory_v0.1.sql) - MySQL 8.0+
- [デモデータ](docs/db/inventory_demo_data_v0.1.sql)

### 開発ガイド
- [AGENT.md](AGENT.md) - プロジェクト固有ルール・Issue管理
- [CLAUDE.md](CLAUDE.md) - AI Agent開発ガイドライン

## クイックスタート

```bash
# データベース起動（Docker Compose）
docker-compose up -d mysql

# スキーマ作成
mysql -h 127.0.0.1 -u root -p < docs/db/inventory_v0.1.sql

# デモデータ投入
mysql -h 127.0.0.1 -u root -p ec_inventory < docs/db/inventory_demo_data_v0.1.sql

# アプリケーション起動
cd apps/inventory-service
cargo run
```

## プロジェクト構成

```
ec-inventory-rust/
├── apps/
│   └── inventory-service/     # Rustバックエンド
├── docs/
│   ├── adr/                   # Architecture Decision Records
│   ├── db/                    # DBスキーマ・デモデータ
│   ├── design/                # 要件定義・UI設計
│   └── issues/                # Issue管理
├── AGENT.md                   # プロジェクトルール
└── CLAUDE.md                  # 開発ガイドライン
```

## ライセンス

（未定）