# API設計書 - API一覧

> 更新日: 2026-02-22  
> 対象: 在庫管理サービス (ec-inventory-rust)

---

## 1. 概要

本書は在庫管理サービスが提供する全APIエンドポイントの一覧である。  
APIは以下の3つのカテゴリに分類される。

| カテゴリ | URIプレフィックス | 用途 | 詳細設計書 |
|---------|-----------------|------|-----------|
| **公開API** | `/v1/inventory/*` | サービス間通信（在庫操作） | [api-inventory.md](./api-inventory.md) |
| **認証API** | `/auth/*` | ユーザー認証・トークン管理 | [api-auth.md](./api-auth.md) |
| **管理画面API（在庫）** | `/admin/*` | 管理画面向け在庫操作 | [api-admin-inventory.md](./api-admin-inventory.md) |
| **管理画面API（ユーザー）** | `/v1/admin/users/*` | ユーザー管理 | [api-admin-users.md](./api-admin-users.md) |
| **ヘルスチェック** | `/health`, `/ready` | 運用監視 | [api-common.md](./api-common.md) |

---

## 2. エンドポイント一覧

### 2.1 公開API（サービス間通信）

| # | メソッド | エンドポイント | 概要 | 対応要件 |
|---|---------|--------------|------|---------|
| INV-01 | `POST` | `/v1/inventory/decrease` | 在庫減算 | 4.2 |
| INV-02 | `POST` | `/v1/inventory/compensate` | 在庫補償 | 4.3 |
| INV-03 | `GET` | `/v1/inventory/{sku_id}` | 在庫照会 | 4.4 |

> **参照**: ADR-004 API設計詳細

### 2.2 認証API

| # | メソッド | エンドポイント | 概要 | 認証 |
|---|---------|--------------|------|------|
| AUTH-01 | `POST` | `/auth/login` | ログイン（JWT取得） | 不要 |
| AUTH-02 | `POST` | `/auth/refresh` | トークンリフレッシュ | 不要 |
| AUTH-03 | `POST` | `/auth/logout` | ログアウト | 必要 |

> **参照**: ADR-009 認証・認可設計（正本）

### 2.3 管理画面API — 在庫管理

| # | メソッド | エンドポイント | 概要 | 対応画面 |
|---|---------|--------------|------|---------|
| ADM-01 | `GET` | `/admin/dashboard/summary` | ダッシュボードサマリー | SCR-001 |
| ADM-02 | `GET` | `/admin/dashboard/alerts` | アラート一覧 | SCR-001 |
| ADM-03 | `GET` | `/admin/inventory` | 在庫一覧（検索・ページネーション） | SCR-002 |
| ADM-04 | `GET` | `/admin/inventory/{sku_id}` | 在庫詳細 | SCR-003 |
| ADM-05 | `POST` | `/admin/inventory/{sku_id}/adjustments` | 在庫調整（手動） | SCR-003 |
| ADM-06 | `GET` | `/admin/inventory/{sku_id}/history` | SKU別変動履歴 | SCR-003 |
| ADM-07 | `GET` | `/admin/ledger` | 台帳検索 | SCR-004 |
| ADM-08 | `GET` | `/admin/ledger/export` | 台帳CSV出力 | SCR-004 |
| ADM-09 | `GET` | `/admin/idempotency-records` | 冪等性レコード検索 | SCR-005 |
| ADM-10 | `POST` | `/admin/import/preview` | インポートプレビュー | SCR-006 |
| ADM-11 | `POST` | `/admin/import/execute` | インポート実行 | SCR-006 |
| ADM-12 | `GET` | `/admin/settings` | システム設定取得 | SCR-007 |
| ADM-13 | `PUT` | `/admin/settings` | システム設定更新 | SCR-007 |

### 2.4 管理画面API — ユーザー管理

| # | メソッド | エンドポイント | 概要 | 対応画面 |
|---|---------|--------------|------|---------|
| USR-01 | `GET` | `/v1/admin/users` | ユーザー一覧取得 | SCR-009 |
| USR-02 | `POST` | `/v1/admin/users` | ユーザー新規作成 | SCR-009 |
| USR-03 | `PUT` | `/v1/admin/users/{id}` | ユーザー更新 | SCR-009 |
| USR-04 | `PUT` | `/v1/admin/users/{id}/password` | パスワードリセット | SCR-009 |
| USR-05 | `GET` | `/v1/admin/users/me` | 自分のプロフィール取得 | SCR-010 |
| USR-06 | `PUT` | `/v1/admin/users/me/password` | 自分のパスワード変更 | SCR-010 |

### 2.5 ヘルスチェック

| # | メソッド | エンドポイント | 概要 | 認証 |
|---|---------|--------------|------|------|
| HC-01 | `GET` | `/health` | Liveness（App起動確認） | 不要 |
| HC-02 | `GET` | `/ready` | Readiness（DB接続確認） | 不要 |

---

## 3. 権限マトリクス

### 3.1 公開API

| エンドポイント | ADMIN | OPERATOR | VIEWER | SERVICE | 認証不要 |
|---------------|:-----:|:--------:|:------:|:-------:|:-------:|
| `POST /v1/inventory/decrease` | ✓ | ✓ | - | ✓ | - |
| `POST /v1/inventory/compensate` | ✓ | ✓ | - | ✓ | - |
| `GET /v1/inventory/{sku_id}` | ✓ | ✓ | ✓ | ✓ | - |

### 3.2 認証API

| エンドポイント | ADMIN | OPERATOR | VIEWER | SERVICE | 認証不要 |
|---------------|:-----:|:--------:|:------:|:-------:|:-------:|
| `POST /auth/login` | - | - | - | - | ✓ |
| `POST /auth/refresh` | - | - | - | - | ✓ |
| `POST /auth/logout` | ✓ | ✓ | ✓ | - | - |

### 3.3 管理画面API

| エンドポイント | ADMIN | OPERATOR | VIEWER | SERVICE |
|---------------|:-----:|:--------:|:------:|:-------:|
| `GET /admin/dashboard/*` | ✓ | ✓(参照) | ✓(参照) | - |
| `GET /admin/inventory` | ✓ | ✓(参照) | ✓(参照) | - |
| `GET /admin/inventory/{sku_id}` | ✓ | ✓(参照) | ✓(参照) | - |
| `POST /admin/inventory/{sku_id}/adjustments` | ✓ | ✓ | - | - |
| `GET /admin/inventory/{sku_id}/history` | ✓ | ✓(参照) | ✓(参照) | - |
| `GET /admin/ledger` | ✓ | ✓(参照) | ✓(参照) | - |
| `GET /admin/ledger/export` | ✓ | ✓(参照) | ✓(参照) | - |
| `GET /admin/idempotency-records` | ✓ | △(参照) | - | - |
| `POST /admin/import/*` | ✓ | ✓ | - | - |
| `GET/PUT /admin/settings` | ✓ | - | - | - |
| `GET/POST /v1/admin/users` | ✓ | - | - | - |
| `PUT /v1/admin/users/{id}` | ✓ | - | - | - |
| `PUT /v1/admin/users/{id}/password` | ✓ | - | - | - |
| `GET /v1/admin/users/me` | ✓ | ✓ | ✓ | - |
| `PUT /v1/admin/users/me/password` | ✓ | ✓ | ✓ | - |
| `GET /health` | - | - | - | - |
| `GET /ready` | - | - | - | - |

> **注**: ロール定義はADR-009 §1.2に準拠

---

## 4. プロトコル共通仕様

| 項目 | 仕様 |
|------|------|
| プロトコル | HTTP/1.1 |
| フォーマット | JSON (`Content-Type: application/json`) |
| 文字コード | UTF-8 |
| 認証方式 | JWT Bearer Token (RS256) |
| バージョニング | URI パスに `/v1` プレフィックス |

> **詳細**: [api-common.md](./api-common.md)

---

## 5. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API共通仕様 | [api-common.md](./api-common.md) |
| 在庫管理API | [api-inventory.md](./api-inventory.md) |
| 認証API | [api-auth.md](./api-auth.md) |
| 管理画面API（在庫） | [api-admin-inventory.md](./api-admin-inventory.md) |
| 管理画面API（ユーザー） | [api-admin-users.md](./api-admin-users.md) |
| 要件定義書 | [../requirements.md](../requirements.md) |
| ADR-004 API設計詳細 | [../../adr/ADR-004-api-design.md](../../adr/ADR-004-api-design.md) |
| ADR-009 認証・認可設計（正本） | [../../adr/ADR-009-authentication-authorization.md](../../adr/ADR-009-authentication-authorization.md) |
| UI画面一覧 | [../ui/ui-screens-index.md](../ui/ui-screens-index.md) |
| UI共通仕様 | [../ui/ui-common.md](../ui/ui-common.md) |
| DBスキーマ | [../../db/inventory_v0.1.sql](../../db/inventory_v0.1.sql) |

---

## 6. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成 |
