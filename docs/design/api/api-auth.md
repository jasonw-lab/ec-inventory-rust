# API設計書 - 認証API

> 更新日: 2026-02-22  
> 対象: 認証・セッション管理API  
> 対応ADR: ADR-009 認証・認可設計（正本）

---

## 1. 概要

ユーザー認証（ログイン/ログアウト）およびJWTトークン管理のAPIを定義する。  
Phase 1では在庫管理サービスが独自にJWTトークンを発行・検証する自己完結型の認証を提供する。

**URIプレフィックス:** `/auth`

---

## 2. エンドポイント一覧

| # | メソッド | エンドポイント | 概要 | 認証 |
|---|---------|--------------|------|------|
| AUTH-01 | `POST` | `/auth/login` | ログイン（JWT取得） | 不要 |
| AUTH-02 | `POST` | `/auth/refresh` | トークンリフレッシュ | 不要 |
| AUTH-03 | `POST` | `/auth/logout` | ログアウト | 必要 |

---

## 3. AUTH-01: ログイン

### 3.1 概要

ユーザー名とパスワードによる認証を行い、JWTトークンペア（Access Token + Refresh Token）を返却する。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/auth/login` |
| **認証** | 不要 |
| **レート制限** | 5回/分/IP |

### 3.2 リクエスト

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Content-Type` | ✓ | `application/json` |

**ボディ:**

```json
{
  "username": "admin",
  "password": "password123"
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `username` | string | ✓ | 1〜64文字、空白不可 |
| `password` | string | ✓ | 1文字以上（空白のみ排除） |

> **設計意図 (Q5対応: 2026-02-22):** ログインエンドポイントの `password` 最小長は「1文字（空白のみ排除）」とする。ユーザー作成・パスワード変更時は8文字以上を強制するが、ログイン時は既存資格標明を検証するだけなので強度ルールを再適用しない（短いパスワードを持つ正規ユーザーがログイン不能になるのを防ぐ）。

### 3.3 レスポンス

#### 成功 — `200 OK`

**レスポンスヘッダー:**

| ヘッダー | 値 | 説明 |
|--------|------|------|
| `Content-Type` | `application/json` | |
| `Set-Cookie` | `refresh_token=<token>; HttpOnly; Secure; SameSite=Strict; Path=/auth/refresh; Max-Age=604800` | ブラウザクライアント向けプライマリ方式 (Q6: 2026-02-22) |

**レスポンスボディ:**

```json
{
  "access_token": "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImludmVudG9yeS1zZXJ2aWNlLWtleS0wMDEifQ...",
  "refresh_token": "dGhpcyBpcyByZWZyZXNoIHRva2Vu...",
  "token_type": "Bearer",
  "expires_in": 1800
}
```

> **Q6対応 (2026-02-22): JSON + httpOnly Cookie デュアル方式を正式採用**
> - ブラウザ（管理画面）: `Set-Cookie` の httpOnly Cookie を優先使用。JSONフィールドは無視する。
> - 非ブラウザ（APIテスト・サービス間等）: JSONボディの `refresh_token` フィールドを使用。

| フィールド | 型 | 説明 |
|-----------|------|------|
| `access_token` | string | JWT Access Token (RS256署名) |
| `refresh_token` | string | Refresh Token |
| `token_type` | string | 常に `"Bearer"` |
| `expires_in` | integer | Access Tokenの有効期限（秒, 30分 = 1800秒） |

**Access Token Claims:**

```json
{
  "alg": "RS256",
  "typ": "JWT",
  "kid": "inventory-service-key-001"
}
```

```json
{
  "sub": "550e8400-e29b-41d4-a716-446655440000",
  "username": "admin",
  "role": "ADMIN",
  "iss": "inventory-service",
  "aud": "inventory-api",
  "iat": 1740100000,
  "exp": 1740101800,
  "jti": "unique-token-id"
}
```

| Claim | 説明 |
|-------|------|
| `sub` | ユーザーID (UUID) |
| `username` | ユーザー名 |
| `role` | ロール (`ADMIN` / `OPERATOR` / `VIEWER` / `SERVICE`) |
| `iss` | 発行者 (`inventory-service`) |
| `aud` | 対象 (`inventory-api`) |
| `iat` | 発行日時 (Unix timestamp) |
| `exp` | 有効期限 (Unix timestamp) |
| `jti` | トークン一意ID |
| `kid` | 鍵ID（ヘッダー）|

#### エラー — `401 Unauthorized`

```json
{
  "error": {
    "code": "INVALID_CREDENTIALS",
    "message": "ユーザー名またはパスワードが正しくありません"
  }
}
```

> **セキュリティ注意**: ユーザー名の存在有無は開示しない。ユーザーが存在しない場合もパスワード不正の場合も同一のメッセージを返す。

#### エラー — `403 Forbidden`

```json
{
  "error": {
    "code": "ACCOUNT_DISABLED",
    "message": "アカウントが無効化されています。管理者に連絡してください"
  }
}
```

#### エラー — `429 Too Many Requests`

```json
{
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "ログイン試行回数が上限に達しました"
  }
}
```

**レスポンスヘッダー:** `Retry-After: 45`

> フロントエンドは `Retry-After` ヘッダーの秒数を使ってカウントダウン表示を行う。

### 3.4 処理フロー

```
[リクエスト受信]
  ↓
[レート制限チェック (Redis: rate:login:{ip})]
  → 超過 → 429 RATE_LIMIT_EXCEEDED (Retry-After ヘッダー付き)
  ↓
[バリデーション] → 失敗 → 400 VALIDATION_ERROR
  ↓
[ユーザー検索 (users テーブル)]
  → 不存在 → 401 INVALID_CREDENTIALS
  ↓
[アカウント状態チェック]
  → 無効 → 403 ACCOUNT_DISABLED
  ↓
[パスワード検証 (Argon2id)]
  → 不一致 → 401 INVALID_CREDENTIALS
  ↓
[JWT発行 (RS256秘密鍵で署名)]
  ↓
[Refresh Token保存 (refresh_tokens テーブル)]
  ↓
[last_login_at 更新]
  ↓
[200 OK + トークンペア返却]
```

### 3.5 副作用

| 処理 | 対象 |
|------|------|
| `users.last_login_at` 更新 | ログイン成功時 |
| `refresh_tokens` レコード作成 | ログイン成功時 |
| Redis `rate:login:{ip}` インクリメント | 毎回（成功/失敗問わず） |

---

## 4. AUTH-02: トークンリフレッシュ

### 4.1 概要

Refresh Tokenを使用して新しいAccess Token + Refresh Tokenペアを取得する。  
**Refresh Token Rotation** を採用し、使用された旧Refresh Tokenは無効化される。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/auth/refresh` |
| **認証** | 不要（Refresh Tokenをボディに含む） |

### 4.2 リクエスト

> **Q1対応 (2026-02-22): Refresh Token入力のデュアル方式**
> ブラウザクライアントは `httpOnly` Cookie で自動送信、非ブラウザクライアントはJSONボディで送信する。
> サーバーは以下の優先順位で Refresh Token を取得する:
> 1. Cookie `refresh_token`（存在すれば最優先）
> 2. JSONボディ `refresh_token`
>
> **CSRF対策:** Cookie方式では `SameSite=Strict` に加え、`Origin` ヘッダー検証を行う。`/auth/refresh` は `Path=/auth/refresh` に限定された Cookie のみを受け入れるため、CSRF リスクは低い。Phase 2 で追加の CSRF トークン方式を検討する。

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Content-Type` | △ (ボディ送信時) | `application/json` |
| `Cookie` | △ (ブラウザ) | `refresh_token=<token>` (自動送信) |

**ボディ（非ブラウザクライアント向け）:**

```json
{
  "refresh_token": "dGhpcyBpcyByZWZyZXNoIHRva2Vu..."
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `refresh_token` | string | △ (Cookie未送信時) | 有効なRefresh Token |

> Cookie と ボディの両方が存在する場合は Cookie を優先する。両方が未指定の場合は `401 TOKEN_INVALID` を返却する。

### 4.3 レスポンス

#### 成功 — `200 OK`

**レスポンスヘッダー:**

| ヘッダー | 値 | 説明 |
|--------|------|------|
| `set-cookie` | `refresh_token=<new_token>; HttpOnly; Secure; SameSite=Strict; Path=/auth/refresh; Max-Age=604800` | ブラウザクライアント向け (Q6) |

**レスポンスボディ:**

```json
{
  "access_token": "eyJhbGciOiJSUzI1NiJ9...(new)",
  "refresh_token": "bmV3IHJlZnJlc2ggdG9r...(new, rotation)",
  "token_type": "Bearer",
  "expires_in": 1800
}
```

#### エラー — `401 Unauthorized`

| ケース | HTTPステータス | エラーコード |
|--------|:---:|-------------|
| Refresh Tokenが無効/不存在 | 401 | `TOKEN_INVALID` |
| Refresh Tokenの有効期限切れ | 401 | `TOKEN_EXPIRED` |
| Refresh Tokenが失効済み（revoked、猶予期間超過） | 401 | `TOKEN_REVOKED` |
| ユーザーアカウントが無効化済み | 403 | `ACCOUNT_DISABLED` |

> **Q5対応 (2026-02-22):** ユーザー無効化時のエラーコードを `TOKEN_REVOKED` から `ACCOUNT_DISABLED` (403) に分離。クライアントはこのコードを受信した場合「アカウントが無効化されています」と表示し、再ログインではなく管理者への連絡を案内する。

```json
{
  "error": {
    "code": "TOKEN_EXPIRED",
    "message": "リフレッシュトークンの有効期限が切れています。再度ログインしてください"
  }
}
```

### 4.4 処理フロー

```
[リクエスト受信]
  ↓
[Refresh Token ハッシュ照合 (refresh_tokens テーブル)]
  → 不存在 → 401 TOKEN_INVALID
  ↓
[有効期限チェック]
  → 期限切れ → 401 TOKEN_EXPIRED
  ↓
[失効チェック (revoked)]
  → 失効済み → 401 TOKEN_REVOKED
  ↓
[ユーザー状態確認]
  → 無効化済み → 403 ACCOUNT_DISABLED
  ↓
[旧Refresh Token無効化 (revoked = TRUE)]
  ↓
[新JWT Access Token発行 (RS256)]
  ↓
[新Refresh Token発行 + 保存]
  ↓
[200 OK + 新トークンペア返却]
```

### 4.5 Refresh Token Rotation（Grace Period付き）

> **Q3対応 (2026-02-22):** ADR-009 §1.4 と整合させ、30秒の猶予期間（Grace Period）を採用する。

```
ログイン時:
  Refresh Token A 発行

リフレッシュ時:
  Refresh Token A → revoked = TRUE, revoked_at = NOW()
  Refresh Token B 発行 (新トークン)

猶予期間内 (30秒以内) に Token A で再リクエスト:
  → 猶予中として許可（同一の Token B を返却）

猶予期間超過後に Token A で再リクエスト:
  → 401 TOKEN_REVOKED（拒否）
```

**猶予期間（Grace Period）の判定ロジック:**

| 条件 | 結果 |
|------|------|
| `revoked = FALSE` | 有効（通常使用可） |
| `revoked = TRUE` かつ `revoked_at > NOW() - 30秒` | 猶予中（再利用許可） |
| `revoked = TRUE` かつ `revoked_at <= NOW() - 30秒` | 失効済み（401拒否） |

- ネットワーク遅延や並行リクエストによる意図しないログアウトを防止する
- 窃取されたトークンの再利用は猶予期間超過後に検知可能
- 参照: ADR-009 §1.3 `refresh_tokens.revoked_at` カラム

### 4.6 Refresh Token ハッシュ仕様

> **Q6対応 (2026-02-22):** `refresh_tokens.token_hash` の生成仕様を固定する。

| 項目 | 仕様 |
|------|------|
| アルゴリズム | **SHA-256** |
| エンコード | **hex（小文字）** |
| ソルト | **なし**（トークン自体が十分なエントロピーを持つ） |
| 入力 | Refresh Tokenの生のバイト列 |
| 出力長 | 64文字（256bit hex） |
| 比較方式 | 定数時間比較（タイミング攻撃対策） |

```
token_hash = hex(SHA-256(refresh_token_raw))
// 例: "a3f2b8c1d4e5f6..." (64文字)
```

> Refresh Tokenは十分な長さ（256bit以上）のCSPRNG生成値であるため、ソルトなしのSHA-256で安全性を担保できる。

---

## 5. AUTH-03: ログアウト

### 5.1 概要

現在のセッション（Access Token + Refresh Token）を無効化する。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/auth/logout` |
| **認証** | 必要（Bearer Token） |

### 5.2 リクエスト

> **Q2対応 (2026-02-22):** ログアウトは**現在のセッションのみ**を失効対象とする。
> 対象のRefresh Tokenは Cookie または ボディで特定する。

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Authorization` | ✓ | `Bearer <access_token>` |
| `Cookie` | △ (ブラウザ) | `refresh_token=<token>` (自動送信) |

**ボディ（任意、非ブラウザクライアント向け）:**

```json
{
  "refresh_token": "dGhpcyBpcyByZWZyZXNoIHRva2Vu..."
}
```

| フィールド | 型 | 必須 | 説明 |
|-----------|------|:---:|------|
| `refresh_token` | string | - | ログアウト対象のRefresh Token（Cookie未送信時に使用） |

> **失効範囲:**
> - Cookie/ボディでRefresh Tokenが提供された場合 → **そのRefresh Tokenのみ** を失効（単一セッション切断）
> - Refresh Tokenが未提供の場合 → **当該ユーザーの全Refresh Token** を失効（全セッション切断）

**レスポンスヘッダー:**

| ヘッダー | 値 | 説明 |
|--------|------|------|
| `Set-Cookie` | `refresh_token=; HttpOnly; Secure; SameSite=Strict; Path=/auth/refresh; Max-Age=0` | Cookie削除（ブラウザ向け） |

### 5.3 レスポンス

#### 成功 — `200 OK`

```json
{
  "message": "ログアウトしました"
}
```

#### エラー — `401 Unauthorized`

```json
{
  "error": {
    "code": "TOKEN_INVALID",
    "message": "無効なトークンです"
  }
}
```

### 5.4 処理フロー

```
[リクエスト受信]
  ↓
[Access Token 検証 (JWT署名 + 有効期限)]
  → 無効 → 401 TOKEN_INVALID
  ↓
[Refresh Token 取得 (Cookie優先 → ボディ → 未提供)]
  ↓
[Refresh Token 失効処理]
  ├── 提供あり → 該当Refresh Tokenのみ revoked = TRUE, revoked_at = NOW()
  └── 未提供  → 当該ユーザーの全Refresh Token revoked = TRUE, revoked_at = NOW()
  ↓
[Access Tokenの jti をRedisブラックリストに追加]
  Redis: SET blacklist:{jti} 1 EX {remaining_ttl}
  ↓
[Set-Cookie: refresh_token削除 (Max-Age=0)]
  ↓
[200 OK]
```

### 5.5 副作用

| 処理 | 対象 |
|------|------|
| `refresh_tokens.revoked = TRUE, revoked_at = NOW()` | 対象Refresh Token（特定 or 全件） |
| Redis `blacklist:{jti}` 設定 | Access Tokenの即時失効（残存TTL分） |
| `Set-Cookie` 削除 | ブラウザのrefresh_token Cookie消去 |

---

## 6. トークンライフサイクル

### 6.1 各トークンの仕様

| トークン | 有効期限 | 保存場所 | 無効化方式 |
|---------|---------|---------|-----------|
| Access Token | 30分 | フロントエンドメモリ | JWT有効期限 + Redisブラックリスト |
| Refresh Token | 7日 | `httpOnly` Cookie or `localStorage` | DBフラグ (`revoked`) |

### 6.2 フロントエンドでのトークン管理

| 項目 | 仕様 |
|------|------|
| Access Token保存先 | メモリ（グローバル変数/State） |
| Refresh Token保存先 | `httpOnly` Cookie（推奨）または `localStorage` |
| 自動リフレッシュ | Access Token期限5分前に `POST /auth/refresh` 実行 |
| セッション切れ | Refresh Token失効時、ログイン画面にリダイレクト |

### 6.3 セッション切れフロー（401 グローバルハンドリング）

```
[API呼び出し] → 401受信
  ↓
[POST /auth/refresh 試行]
  ├─ 成功: 新Access Tokenで元のAPIをリトライ
  └─ 失敗: ローカルトークン削除 → アラート表示 → ログイン画面リダイレクト
```

- リフレッシュリトライ: 自動（1回のみ、無限ループ防止）
- リダイレクトタイミング: アラート表示3秒後
- 戻りURL保持: `?redirect=` パラメータでログイン後に元の画面に復帰

---

## 7. セキュリティ考慮事項

| 項目 | 対策 |
|------|------|
| パスワード保存 | Argon2id ハッシュ（memory=19456KB, iterations=2, parallelism=1） |
| ブルートフォース | レート制限 — 5回/分/IP |
| ユーザー名列挙 | 存在有無を開示しない（常に同一の401メッセージ） |
| トークン窃取 | 短い有効期限 (30分) + Refresh Token Rotation |
| ログアウト後の不正利用 | Redisブラックリストによる即時失効 |
| HTTPS | 必須（リバースプロキシ経由） |
| Redis障害時（Phase 1） | **Fail-Open:** ブラックリスト照会をスキップ（JWT署名検証のみで認証許可）。可用性優先の設計判断 |

> **Q4対応 (2026-02-22): Redis障害時のFail-Open方針の明文化**
>
> | Phase | 方針 | 理由 |
> |-------|------|------|
> | Phase 1（単独稼働） | **Fail-Open** | 可用性優先。ログアウト済みトークンが最大30分有効になるリスクを許容 |
> | Phase 2（ec-demo統合） | **Fail-Closed** | セキュリティ優先。Redis障害時は認証拒否 (401) を返却 |
>
> Phase 1のFail-Openリスク:
> - ログアウト済みAccess Tokenが最大30分（残存TTL分）有効
> - `tokens_invalid_before` によるbulk revokeは DB参照のため影響なし
> - 本番環境では Redis Sentinel / Cluster による高可用性構成を推奨
>
> 参照: ADR-009 §1.6, §セキュリティ考慮事項

---

## 8. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API共通仕様 | [api-common.md](./api-common.md) |
| API一覧 | [api-index.md](./api-index.md) |
| ADR-009 認証・認可設計（正本） | [../../adr/ADR-009-authentication-authorization.md](../../adr/ADR-009-authentication-authorization.md) |
| SCR-008 ログイン画面 | [../ui/SCR-008-login.md](../ui/SCR-008-login.md) |

---

## 9. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成（ADR-009の内容を詳細化） |
| 2026-02-22 | 1.1 | QA対応: Refresh Token入力デュアル方式(Q1), ログアウト失効範囲明確化(Q2), Grace Period整合(Q3), Redis Fail-Open明文化(Q4), ACCOUNT_DISABLED分離(Q5), ハッシュ仕様固定(Q6), ADR参照統一(Q7) |
