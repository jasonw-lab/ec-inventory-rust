# API設計書 - ユーザー管理API

> 更新日: 2026-02-22  
> 対象: ユーザー管理・プロフィールAPI  
> 対応画面: SCR-009, SCR-010  
> 対応ADR: ADR-009 認証・認可設計（正本）

---

## 1. 概要

ユーザーアカウントのCRUD操作およびプロフィール管理のAPIを定義する。  
管理者（ADMIN）向けのユーザー管理と、全ロール向けのプロフィール/パスワード変更を提供する。

**URIプレフィックス:** `/v1/admin/users`

---

## 2. エンドポイント一覧

| # | メソッド | エンドポイント | 概要 | 権限 | 対応画面 |
|---|---------|--------------|------|------|---------|
| USR-01 | `GET` | `/v1/admin/users` | ユーザー一覧取得 | ADMIN | SCR-009 |
| USR-02 | `POST` | `/v1/admin/users` | ユーザー新規作成 | ADMIN | SCR-009 |
| USR-03 | `PUT` | `/v1/admin/users/{id}` | ユーザー更新 | ADMIN | SCR-009 |
| USR-04 | `PUT` | `/v1/admin/users/{id}/password` | パスワードリセット | ADMIN | SCR-009 |
| USR-05 | `GET` | `/v1/admin/users/me` | 自分のプロフィール取得 | 全ロール | SCR-010 |
| USR-06 | `PUT` | `/v1/admin/users/me/password` | 自分のパスワード変更 | 全ロール | SCR-010 |

---

## 3. USR-01: ユーザー一覧取得

### 3.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/v1/admin/users` |
| **対応画面** | SCR-009 |
| **権限** | ADMIN のみ |
| **呼び出しタイミング** | 初期表示、フィルター変更時 |

### 3.2 リクエスト — クエリパラメータ

| パラメータ | 型 | 必須 | デフォルト | 説明 |
|-----------|------|:---:|----------|------|
| `username` | string | - | - | ユーザー名（部分一致検索） |
| `role` | string | - | - | `ADMIN` / `OPERATOR` / `VIEWER` / `SERVICE` |
| `is_active` | boolean | - | - | `true`（有効）/ `false`（無効） |
| `sort_by` | string | - | `created_at_desc` | `username_asc` / `role_asc` / `created_at_desc` / `last_login_at_desc` |
| `page` | integer | - | `1` | ページ番号 |
| `per_page` | integer | - | `20` | 1ページあたりの件数 |

### 3.3 レスポンス — `200 OK`

> **Q8対応 (2026-02-22):** api-commonのページネーション共通仕様（`items` + `pagination`）に統一。

```json
{
  "items": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440001",
      "username": "admin",
      "role": "ADMIN",
      "is_active": true,
      "last_login_at": "2026-02-22T10:00:00Z",
      "created_at": "2026-02-01T00:00:00Z",
      "updated_at": "2026-02-22T10:00:00Z"
    },
    {
      "id": "550e8400-e29b-41d4-a716-446655440002",
      "username": "operator01",
      "role": "OPERATOR",
      "is_active": true,
      "last_login_at": "2026-02-15T08:00:00Z",
      "created_at": "2026-02-05T00:00:00Z",
      "updated_at": "2026-02-15T08:00:00Z"
    }
  ],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_items": 4,
    "total_pages": 1
  }
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `items[].id` | string (UUID) | ユーザーID |
| `items[].username` | string | ユーザー名 |
| `items[].role` | string | ロール (`ADMIN` / `OPERATOR` / `VIEWER` / `SERVICE`) |
| `items[].is_active` | boolean | 有効フラグ |
| `items[].last_login_at` | string / null | 最終ログイン日時 |
| `items[].created_at` | string | 作成日時 |
| `items[].updated_at` | string | 更新日時 |
| `pagination.current_page` | integer | 現在のページ番号 |
| `pagination.per_page` | integer | 1ページの件数 |
| `pagination.total_items` | integer | 総件数 |
| `pagination.total_pages` | integer | 総ページ数 |

---

## 4. USR-02: ユーザー新規作成

### 4.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/v1/admin/users` |
| **対応画面** | SCR-009 |
| **権限** | ADMIN のみ |

### 4.2 リクエスト

```json
{
  "username": "new_operator",
  "password": "securePassword123",
  "role": "OPERATOR"
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `username` | string | ✓ | 3〜64文字、英数字+アンダースコア (`[A-Za-z0-9_]`) |
| `password` | string | ✓ | 8文字以上 |
| `role` | string | ✓ | `ADMIN` / `OPERATOR` / `VIEWER` |

> **注**: SERVICEロールはAPI経由での作成不可（初期セットアップのみ）。詳細は§3.4「SERVICEロール運用ポリシー」を参照。

### 3.4 SERVICEロール運用ポリシー

> **Q13対応 (2026-02-22):** SERVICEロールの取り扱いルールを1箇所に集約。

| 項目 | ルール |
|------|------|
| 作成 | **不可**。ユーザー管理API経由ではSERVICEロールのユーザーを作成できない |
| 一覧表示 | **表示される**。USR-01の結果に含まれる（`role` フィルターで絞り込み可） |
| 編集 | **不可**。USR-03で `422 SERVICE_ROLE_READONLY` を返却 |
| パスワードリセット | **不可**。USR-04で `422 SERVICE_ROLE_READONLY` を返却 |
| 無効化 | **不可**。USR-03で `is_active: false` の送信も `SERVICE_ROLE_READONLY` で拒否 |
| 認証方式 | 起動時生成の長寿命JWT（ADR-009 §1.7 M2M認証参照） |
| DB永続化 | 不要。`users` テーブルにダミーアカウントを作成しない |
| Phase 2 | 外部Authサービスとの同期でDBに現れる可能性があるが、Phase 1では読み取り専用 |

### 4.3 レスポンス

#### 成功 — `201 Created`

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440005",
  "username": "new_operator",
  "role": "OPERATOR",
  "is_active": true,
  "created_at": "2026-02-22T11:00:00Z"
}
```

#### エラー — `400 Bad Request`

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "入力値が不正です",
    "details": {
      "field": "username",
      "reason": "3〜64文字の英数字で入力してください"
    }
  }
}
```

#### エラー — `422 Unprocessable Entity`

```json
{
  "error": {
    "code": "DUPLICATE_USERNAME",
    "message": "このユーザー名は既に使用されています",
    "details": {
      "username": "new_operator"
    }
  }
}
```

### 4.4 処理フロー

```
[リクエスト受信]
  ↓
[権限チェック] → ADMIN以外 → 403 FORBIDDEN
  ↓
[バリデーション] → 失敗 → 400 VALIDATION_ERROR
  ↓
[ユーザー名重複チェック] → 重複 → 422 DUPLICATE_USERNAME
  ↓
[パスワードハッシュ化 (Argon2id)]
  ↓
[ユーザーレコード作成 (users テーブル)]
  ↓
[201 Created]
```

---

## 5. USR-03: ユーザー更新

### 5.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `PUT` |
| **URI** | `/v1/admin/users/{id}` |
| **対応画面** | SCR-009 |
| **権限** | ADMIN のみ |

### 5.2 パスパラメータ

| パラメータ | 型 | 説明 |
|-----------|------|------|
| `id` | string (UUID) | ユーザーID |

### 5.3 リクエスト

```json
{
  "role": "VIEWER",
  "is_active": false
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `role` | string | - | `ADMIN` / `OPERATOR` / `VIEWER` |
| `is_active` | boolean | - | `true` / `false` |

> **注**: ユーザー名は変更不可

### 5.4 レスポンス

#### 成功 — `200 OK`

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440002",
  "username": "operator01",
  "role": "VIEWER",
  "is_active": false,
  "updated_at": "2026-02-22T11:00:00Z"
}
```

#### エラー — `404 Not Found`

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "指定されたユーザーが見つかりません",
    "details": { "id": "nonexistent-uuid" }
  }
}
```

#### エラー — `422 Unprocessable Entity`

| ケース | エラーコード | メッセージ |
|--------|-------------|----------|
| 自分自身のロール変更 | `SELF_ROLE_CHANGE` | 自分自身のロールは変更できません |
| 自分自身の無効化 | `SELF_DEACTIVATION` | 自分自身を無効化できません |
| 最後のADMIN無効化 | `LAST_ADMIN_DEACTIVATION` | 最後の管理者ユーザーを無効化できません |
| SERVICEロールの編集 | `SERVICE_ROLE_READONLY` | SERVICEロールのユーザーは編集できません |

```json
{
  "error": {
    "code": "SELF_ROLE_CHANGE",
    "message": "自分自身のロールは変更できません。他の管理者に依頼してください"
  }
}
```

### 5.5 セッション強制切断

> **Q10/Q11対応 (2026-02-22):** 全Access Token無効化方式を `tokens_invalid_before` タイムスタンプ方式に統一。`blacklist:user:{user_id}` は廃止。

ユーザーの**無効化**（`is_active: false`）時、対象ユーザーの全セッションを即時強制切断する。

| 処理 | 対象 |
|------|------|
| `users.tokens_invalid_before = NOW()` | 全既存Access Tokenを無効化（JWT検証ミドルウェアで `iat < tokens_invalid_before` を判定） |
| `UPDATE refresh_tokens SET revoked=TRUE, revoked_at=NOW() WHERE user_id=? AND revoked=FALSE` | 全Refresh Tokenを失効 |

**JWT検証ミドルウェアでの必須判定順序:**

```
1. JWT署名・有効期限チェック
2. Redisブラックリスト照合 (blacklist:{jti}) → ログアウト時の即時失効
3. users.tokens_invalid_before 照合 → iat < tokens_invalid_before なら 401（bulk revoke）
4. users.is_active 照合 → false なら 403 ACCOUNT_DISABLED
```

> 参照: ADR-009 §1.4「ユーザー無効化・パスワード変更時の全セッション強制切断 (Q8)」

### 5.6 制約事項

| 制約 | 説明 |
|------|------|
| 自分自身のロール変更 | 不可（他のADMINが変更する必要あり） |
| 自分自身の無効化 | 不可（他のADMINが無効化する必要あり） |
| 最後のADMIN無効化 | 不可（ADMIN >= 1名を維持） |
| ユーザー削除 | 不可（無効化のみ許可、データ保全のため） |
| SERVICEロールの編集 | 不可（一覧表示のみ） |

---

## 6. USR-04: パスワードリセット（管理者による）

### 6.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `PUT` |
| **URI** | `/v1/admin/users/{id}/password` |
| **対応画面** | SCR-009 |
| **権限** | ADMIN のみ |

### 6.2 パスパラメータ

| パラメータ | 型 | 説明 |
|-----------|------|------|
| `id` | string (UUID) | 対象ユーザーID |

### 6.3 リクエスト

```json
{
  "new_password": "newSecurePassword123"
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `new_password` | string | ✓ | 8文字以上 |

### 6.4 レスポンス

#### 成功 — `200 OK`

```json
{
  "message": "パスワードをリセットしました",
  "user_id": "550e8400-e29b-41d4-a716-446655440002",
  "sessions_invalidated": true
}
```

#### エラー — `404 Not Found`

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "指定されたユーザーが見つかりません"
  }
}
```

#### エラー — `422 Unprocessable Entity`

| ケース | エラーコード |
|--------|-------------|
| SERVICEロールのパスワード変更 | `SERVICE_ROLE_READONLY` |

### 6.5 副作用（セッション強制切断）

パスワードリセット時、対象ユーザーの全セッションを即時強制切断する。

| 処理 | 対象 |
|------|------|
| `users.tokens_invalid_before = NOW()` | 全既存Access Tokenを無効化 |
| `UPDATE refresh_tokens SET revoked=TRUE, revoked_at=NOW() WHERE user_id=? AND revoked=FALSE` | 全Refresh Tokenを失効 |

> 対象ユーザーは次回アクセス時にログイン画面にリダイレクトされる。

---

## 7. USR-05: 自分のプロフィール取得

### 7.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/v1/admin/users/me` |
| **対応画面** | SCR-010 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 7.2 レスポンス — `200 OK`

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440001",
  "username": "admin",
  "role": "ADMIN",
  "is_active": true,
  "last_login_at": "2026-02-22T10:00:00Z",
  "created_at": "2026-02-01T00:00:00Z"
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `id` | string (UUID) | ユーザーID |
| `username` | string | ユーザー名 |
| `role` | string | ロール |
| `is_active` | boolean | 有効フラグ |
| `last_login_at` | string / null | 最終ログイン日時 |
| `created_at` | string | 作成日時 |

> **注**: JWTの `sub` クレームからユーザーIDを取得して照会する。

---

## 8. USR-06: 自分のパスワード変更

### 8.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `PUT` |
| **URI** | `/v1/admin/users/me/password` |
| **対応画面** | SCR-010 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 8.2 リクエスト

```json
{
  "current_password": "oldPassword123",
  "new_password": "newSecurePassword456"
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `current_password` | string | ✓ | 現在のパスワードと一致 |
| `new_password` | string | ✓ | 8文字以上 |

### 8.3 レスポンス

#### 成功 — `200 OK`

```json
{
  "message": "パスワードを変更しました",
  "sessions_invalidated": true
}
```

#### エラー — `401 Unauthorized`

> **Q12対応 (2026-02-22):** パスワード変更専用のエラーコード `CURRENT_PASSWORD_INVALID` を採用。ログインAPIの `INVALID_CREDENTIALS` との混同を防ぎ、クライアント側でのエラーハンドリング分岐を明確化する。

```json
{
  "error": {
    "code": "CURRENT_PASSWORD_INVALID",
    "message": "現在のパスワードが正しくありません"
  }
}
```

#### エラー — `400 Bad Request`

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "パスワードは8文字以上で入力してください",
    "details": {
      "field": "new_password",
      "reason": "8文字以上"
    }
  }
}
```

### 8.4 処理フロー

```
[リクエスト受信]
  ↓
[Access Token からユーザーID取得]
  ↓
[現在のパスワード検証 (Argon2id)]
  → 不一致 → 401 CURRENT_PASSWORD_INVALID
  ↓
[新パスワードバリデーション]
  → 失敗 → 400 VALIDATION_ERROR
  ↓
[パスワードハッシュ更新 (Argon2id)]
  ↓
[全セッション無効化]
  ├── Refresh Token全件 revoked = TRUE
  └── Redis blacklist:user:{user_id} 設定
  ↓
[200 OK]
```

### 8.5 副作用

| 処理 | 対象 |
|------|------|
| パスワードハッシュ更新 | `users.password_hash` |
| Refresh Token 全件無効化 | `UPDATE refresh_tokens SET revoked=TRUE, revoked_at=NOW() WHERE user_id=? AND revoked=FALSE` |
| Access Token 全件無効化 | `users.tokens_invalid_before = NOW()` |
| ログイン画面リダイレクト | フロントエンドが200受信後、ログイン画面にリダイレクト |

> **注**: パスワード変更後は全端末のセッションが切断され、再ログインが必要。  
> フロントエンドはトースト「パスワードを変更しました」を表示後、3秒後にSCR-008にリダイレクトする。

---

## 9. データモデル参照

### 9.1 users テーブル

| カラム名 | 型 | 制約 | 説明 |
|----------|-----|------|------|
| `id` | CHAR(36) | PK | ユーザーID (UUID) |
| `username` | VARCHAR(64) | UNIQUE, NOT NULL | ログインID |
| `password_hash` | VARCHAR(255) | NOT NULL | Argon2idハッシュ |
| `role` | ENUM | NOT NULL | `ADMIN` / `OPERATOR` / `VIEWER` / `SERVICE` |
| `is_active` | BOOLEAN | NOT NULL, DEFAULT TRUE | 有効フラグ |
| `created_at` | DATETIME(6) | NOT NULL | 作成日時 |
| `updated_at` | DATETIME(6) | NOT NULL | 更新日時 |
| `last_login_at` | DATETIME(6) | NULL | 最終ログイン日時 |

### 9.2 refresh_tokens テーブル

| カラム名 | 型 | 制約 | 説明 |
|----------|-----|------|------|
| `id` | BIGINT UNSIGNED | PK, AUTO_INCREMENT | トークンID |
| `user_id` | CHAR(36) | FK → users.id | ユーザーID |
| `token_hash` | VARCHAR(255) | UNIQUE | Refresh Tokenのハッシュ |
| `expires_at` | DATETIME(6) | NOT NULL | 有効期限 |
| `revoked` | BOOLEAN | DEFAULT FALSE | 失効フラグ |
| `created_at` | DATETIME(6) | NOT NULL | 作成日時 |

> **参照**: ADR-009 §1.3

---

## 10. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API共通仕様 | [api-common.md](./api-common.md) |
| API一覧 | [api-index.md](./api-index.md) |
| 認証API | [api-auth.md](./api-auth.md) |
| ADR-009 認証・認可設計（正本） | [../../adr/ADR-009-authentication-authorization.md](../../adr/ADR-009-authentication-authorization.md) |
| SCR-009 ユーザー管理 | [../ui/SCR-009-user-management.md](../ui/SCR-009-user-management.md) |
| SCR-010 マイプロフィール | [../ui/SCR-010-user-profile.md](../ui/SCR-010-user-profile.md) |

---

## 11. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成（ADR-009、SCR-009/010の仕様を集約・詳細化） |
| 2026-02-22 | 1.1 | QA対応: ページネーション統一(Q8), tokens_invalid_before統一(Q10/Q11), CURRENT_PASSWORD_INVALID分離(Q12), SERVICEロールポリシー集約(Q13), ADR参照統一(Q14) |
