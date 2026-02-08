# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 言語設定
- **日本語で応答する**（コード・コマンド・技術用語は英語可）

## プロジェクト概要

EC向け在庫管理マイクロサービス。Rust + Axum + SeaORM によるバックエンドと Ant Design Pro によるフロントエンドで構成。

| アプリ | パス | 技術 |
|--------|------|------|
| Backend API | `apps/inventory-service/` | Rust + Axum + SeaORM + MySQL 8.0 |
| Frontend UI | `apps/inventory-admin/` | React 19 + Ant Design Pro + UmiJS |

## ビルド・テスト・実行

### Backend (Rust)

```bash
cd apps/inventory-service

# ビルド
cargo build

# テスト実行（全E2Eテスト）
cargo test

# 単一テスト実行
cargo test e2e_health
cargo test test_function_name

# Lintチェック
cargo clippy --all-targets --all-features

# フォーマット
cargo fmt

# 開発サーバー起動（MySQL必須）
cargo run
```

### Frontend (React)

```bash
cd apps/inventory-admin

# 依存インストール
npm install

# 開発サーバー起動（ポート3000）
npm run start:dev

# ビルド
npm run build

# Lint
npm run lint

# テスト
npm test
```

### データベース

```bash
# MySQL起動（Docker Compose）
cd apps/inventory-service
docker-compose up -d mysql

# スキーマ作成
mysql -h 127.0.0.1 -u root -p < docs/db/inventory_v0.1.sql

# デモデータ投入
mysql -h 127.0.0.1 -u root -p inventory_db < docs/db/inventory_demo_data_v0.1.sql
```

## アーキテクチャ

### Backend レイヤー構成

```
src/
├── api/           # Axum ルーター・ハンドラー・DTO
│   ├── routes.rs  # ルート定義、AppState
│   ├── handlers/  # エンドポイントハンドラー
│   ├── dto/       # リクエスト/レスポンス型
│   └── error.rs   # APIエラー型
├── domain/        # ドメインモデル・ビジネスロジック
├── service/       # ユースケース層（InventoryService）
├── repository/    # リポジトリ trait と実装
├── infrastructure/
│   ├── persistence/  # SeaORM エンティティ・DB接続
│   └── tracing.rs    # ログ設定
└── config/        # 環境設定
```

### API構成

- **Public API**: `/v1/inventory/*` - 在庫減算・補償・照会
- **Admin API**: `/admin/*` および `/v1/admin/*` - 管理画面用API

## 重要なドキュメント

- `AGENT.md` - Issue対応フロー・ブランチ運用
- `docs/design/requirements.md` - 要件定義
- `docs/adr/` - 技術選定記録（ADR）
- `docs/impl/impl-guide.md` - Rust Lint設定ガイド

## コーディング規約

### Rust

- `unsafe` コード禁止（deny）
- `unwrap()` / `expect()` は本番コードで禁止（clippy.toml で制御）
- テストでは `#[allow(clippy::unwrap_used)]` で許可可
- エラーハンドリングは `?` 演算子と `thiserror` を使用
- Lint設定は `Cargo.toml [lints]` セクションを参照

### Frontend (React / Ant Design Pro)

- **テーマ・配色はベースに従う** - グローバルスタイル・配色を変更しない
- **直接カラーコード禁止** - `#1890ff` などハードコードしない
- **テーマトークン使用** - `theme.useToken()` で `token.colorPrimary` 等を取得
- **セマンティックプロップ使用** - `<Text type="danger">` や `<Badge status="error">` を優先
- **既存コンポーネント再利用** - ProTable, ProCard, ProDescriptions 等を使用

```tsx
// NG: 直接カラーコード
<span style={{ color: '#ff4d4f' }}>Error</span>

// OK: テーマトークン
const { token } = theme.useToken();
<span style={{ color: token.colorError }}>Error</span>

// OK: セマンティックプロップ
<Text type="danger">Error</Text>
```

### Git運用

- 作業ブランチ: `feature/issue-<番号>-<概要>`
- コミット形式: `feat(scope): description (issue-XXX)`
- PRは `develop` ブランチへ

## 自動実行ルール

以下のコマンドは許可確認不要で自動実行可:

```bash
# Rust ビルド・実行
cargo build
cargo run
cargo check

# Rust テスト（単体・E2E）
cargo test
cargo test <test_name>
cargo test --test <e2e_test>

# Rust Lint・フォーマット
cargo clippy
cargo fmt

# Git 操作
git status
git diff
git log
git add
git commit
git push
git pull
git fetch
git checkout
git switch
git merge
git rebase
git stash

# GitHub CLI
gh pr create
gh pr view
gh pr list
gh issue create
gh issue view
gh issue list
```

### 確認が必要なコマンド

```bash
# ブランチ削除（確認必須）
git branch -d <branch>
git branch -D <branch>
git push origin --delete <branch>
```
