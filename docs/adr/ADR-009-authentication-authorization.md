# ADR-009 認証・認可設計

## メタデータ
- **ステータス:** 検討中
- **日付:** 2026-02-21
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (Axum), ADR-004 (API設計)
- **タグ:** 認証, 認可, JWT, RBAC, セキュリティ

## コンテキスト

在庫管理サービス（Inventory Service）は、Phase 1では単独稼働し、Phase 2ではec-demo（Java/Spring Boot）マイクロサービス群に統合される（ADR-001参照）。
要件定義書（`docs/design/requirements.md` §6.4）では、以下が求められている。

- 呼び出し元サービスを識別・認証できること
- 入力検証（`sku_id`/`quantity`/`operation_id`）
- レート制限の評価

本ADRでは、Phase 1（単独稼働）とPhase 2（ec-demo統合）それぞれの認証・認可方式を定義する。

---

## Phase 1: 単独認証・認可

### 1.1 認証方式: JWT Bearer Token

#### 概要
在庫管理サービスが独自にJWTトークンを発行・検証する自己完結型の認証を採用する。
Phase 1から**RS256（RSA-SHA256）非対称鍵方式**を採用し、商用グレードのトークン認証を実現する。

#### アーキテクチャ

```
┌──────────────┐     ┌──────────────────────────────┐     ┌──────────┐
│  管理画面     │────▶│   Inventory Service (Axum)   │────▶│  MySQL   │
│  (Frontend)  │     │                              │     │          │
└──────────────┘     │  ┌────────────────────────┐  │     └──────────┘
                     │  │ Auth Middleware (tower) │  │
   POST /auth/login  │  │  ・JWT検証 (RS256)      │  │     ┌──────────┐
   ─────────────────▶│  │  ・Blacklist照会(Redis) │  │────▶│  Redis   │
   ◀─── JWT Token    │  │  ・Role抽出            │  │     │          │
                     │  │  ・Rate Limit (Redis)   │  │     │ ・Blacklist│
                     │  └────────────────────────┘  │     │ ・Rate Limit│
                     │                              │     └──────────┘
                     │  ┌────────────────────────┐  │
                     │  │ users テーブル          │  │
                     │  │  ・パスワード(Argon2)   │  │
                     │  │  ・ロール               │  │
                     │  └────────────────────────┘  │
                     └──────────────────────────────┘
```

#### JWT仕様

| 項目 | 値 |
|------|-----|
| アルゴリズム | **RS256 (RSA-SHA256)** |
| 署名鍵 | RSA秘密鍵 (2048-bit以上、PEM形式) |
| 検証鍵 | RSA公開鍵 (PEM形式) |
| 鍵ファイルパス | 環境変数 `JWT_PRIVATE_KEY_PATH` / `JWT_PUBLIC_KEY_PATH` |
| Access Token有効期限 | 30分 |
| Refresh Token有効期限 | 7日 |
| Issuer (`iss`) | `inventory-service` |
| Subject (`sub`) | ユーザーID (UUID) |
| Key ID (`kid`) | 鍵ローテーション対応用（ヘッダーに含む） |

#### RS256を採用する理由

| 観点 | HS256 (共有鍵) | RS256 (非対称鍵) |
|------|----------------|------------------|
| 鍵漏洩リスク | 署名/検証に同一鍵 → 漏洩時に偽造可能 | 秘密鍵は発行側のみ保持、検証側は公開鍵 |
| Phase 2移行 | RS256への移行作業が必要 | **変更不要** |
| 鍵ローテーション | 全サービスで同時鍵交換が必要 | 公開鍵の配布のみ |
| マイクロサービス適性 | 全サービスに秘密鍵を共有 | 検証側に公開鍵のみ配布 |
| 業界標準 | 開発・テスト用途 | **商用環境の標準** |

#### 鍵管理

```bash
# RSA鍵ペアの生成
openssl genrsa -out keys/private.pem 2048
openssl rsa -in keys/private.pem -pubout -out keys/public.pem
```

- **秘密鍵 (`private.pem`)**: JWT署名に使用。Inventory Serviceのみ保持。
- **公開鍵 (`public.pem`)**: JWT検証に使用。Phase 2でec-demoの各サービスに配布可能。
- **保管**: Kubernetes Secret / Volume Mount。環境変数にはファイルパスのみ設定。
- **ローテーション**: `kid` (Key ID) をJWTヘッダーに含め、複数鍵の並行運用を可能にする。

#### Claimsペイロード

```json
// JWT Header
{
  "alg": "RS256",
  "typ": "JWT",
  "kid": "inventory-service-key-001"
}

// JWT Payload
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

- **`kid`**: 鍵ローテーション時に検証側が正しい公開鍵を選択するためのID
- **`aud`**: トークン対象サービスの識別（Phase 2での誤用防止）
- **`jti`**: トークン一意性（リプレイ攻撃対策として将来活用可能）

#### パスワードハッシュ
- **アルゴリズム:** Argon2id（推奨パラメータ: memory=19456KB, iterations=2, parallelism=1）
- **ライブラリ:** `argon2` クレート

### 1.2 認可方式: RBAC（Role-Based Access Control）

#### ロール定義

| ロール | 説明 | 権限 |
|--------|------|------|
| `ADMIN` | 管理者 | 全操作（ユーザー管理含む） |
| `OPERATOR` | 運用担当 | 在庫操作（decrease/compensate）、照会、監査ログ閲覧 |
| `VIEWER` | 閲覧者 | 在庫照会のみ |
| `SERVICE` | サービス間通信 | API全操作（ユーザー管理除外）|

#### エンドポイント別アクセス制御

| エンドポイント | ADMIN | OPERATOR | VIEWER | SERVICE | 認証不要 |
|---------------|:-----:|:--------:|:------:|:-------:|:-------:|
| `POST /auth/login` | - | - | - | - | ✓ |
| `POST /auth/refresh` | - | - | - | - | ✓ |
| `POST /auth/logout` | ✓ | ✓ | ✓ | - | - |
| `GET  /health` | - | - | - | - | ✓ |
| `GET  /ready` | - | - | - | - | ✓ |
| `POST /v1/inventory/decrease` | ✓ | ✓ | - | ✓ | - |
| `POST /v1/inventory/compensate` | ✓ | ✓ | - | ✓ | - |
| `GET  /v1/inventory/{sku_id}` | ✓ | ✓ | ✓ | ✓ | - |
| `GET  /v1/admin/*` | ✓ | - | - | - | - |

### 1.3 ユーザーテーブル設計

#### テーブル: `users`

| カラム名 | 型 | 制約 | 説明 |
|----------|-----|------|------|
| `id` | CHAR(36) | PK | ユーザーID (UUID) |
| `username` | VARCHAR(64) | UNIQUE, NOT NULL | ログインID |
| `password_hash` | VARCHAR(255) | NOT NULL | Argon2idハッシュ |
| `role` | ENUM('ADMIN','OPERATOR','VIEWER','SERVICE') | NOT NULL | ロール |
| `is_active` | BOOLEAN | NOT NULL, DEFAULT TRUE | 有効フラグ |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 作成日時 |
| `updated_at` | DATETIME(6) | NOT NULL, DEFAULT ON UPDATE | 更新日時 |
| `last_login_at` | DATETIME(6) | NULL | 最終ログイン日時 |
| `tokens_invalid_before` | DATETIME(6) | NULL | この日時より前に発行されたAccess Tokenを一括無効化 (Q8: bulk revoke) |

#### テーブル: `refresh_tokens`

| カラム名 | 型 | 制約 | 説明 |
|----------|-----|------|------|
| `id` | BIGINT UNSIGNED | PK, AUTO_INCREMENT | トークンID |
| `user_id` | CHAR(36) | FK → users.id, NOT NULL | ユーザーID |
| `token_hash` | VARCHAR(255) | UNIQUE, NOT NULL | Refresh Tokenのハッシュ |
| `expires_at` | DATETIME(6) | NOT NULL | 有効期限 |
| `revoked` | BOOLEAN | NOT NULL, DEFAULT FALSE | 失効フラグ |
| `revoked_at` | DATETIME(6) | NULL | 失効日時 (Q3: 30秒猶予判定用。revoke時に NOW() をセット) |
| `created_at` | DATETIME(6) | NOT NULL, DEFAULT | 作成日時 |

- **INDEX:** `user_id`, `expires_at` (クリーンアップ用)

> **Grace Period 判定ロジック (Q3):**
> ```
> revoked = FALSE                                                   → 有効
> revoked = TRUE AND revoked_at > NOW() - INTERVAL 30 SECOND       → 猶予中（再利用許可）
> revoked = TRUE AND revoked_at <= NOW() - INTERVAL 30 SECOND      → 失効済み（拒否）
> ```

### 1.4 認証API

#### POST `/auth/login`

```json
// Request
{
  "username": "admin",
  "password": "password123"
}

// Response 200 OK
{
  "access_token": "eyJhbGciOiJSUzI1NiJ9...",
  "refresh_token": "dGhpcyBpcyByZWZyZXNo...",
  "token_type": "Bearer",
  "expires_in": 1800
}

// Response 401 Unauthorized
{
  "error": {
    "code": "INVALID_CREDENTIALS",
    "message": "ユーザー名またはパスワードが正しくありません"
  }
}
```

#### POST `/auth/refresh`

```json
// Request
{
  "refresh_token": "dGhpcyBpcyByZWZyZXNo..."
}

// Response 200 OK
{
  "access_token": "eyJhbGciOiJSUzI1NiJ9...(new)",
  "refresh_token": "bmV3IHJlZnJlc2ggdG9r...(new, rotation)",
  "token_type": "Bearer",
  "expires_in": 1800
}
```

- **Refresh Token Rotation:** refresh使用時に旧トークンを無効化し、新しいペアを発行する。
- **Grace Period (猶予期間):** ネットワーク遅延や並行リクエストによる競合での意図しないログアウトを防ぐため、旧Refresh Tokenは無効化後も **30秒間** は再利用を許容する。`revoked_at` カラムに失効日時をセットし、`revoked_at > NOW() - INTERVAL 30 SECOND` の間は再利用を許可する（Q3対応）。

#### POST `/auth/logout`

```json
// Request (Authorization: Bearer <access_token>)
// Body: なし

// Response 200 OK
{
  "message": "ログアウトしました"
}
```

- Refresh Tokenを `revoked = TRUE, revoked_at = NOW()` に更新（MySQL）。
- Access Tokenの `jti` をRedisブラックリストに追加（即時失効）。

#### ユーザー無効化・パスワード変更時の全セッション強制切断 (Q8)

`users.tokens_invalid_before = NOW()` を更新することで、当該ユーザーが保有する全Access Tokenを無効化する。個々のjtiを列挙する必要がないため、JWTのステートレス性を維持しつつbulk revokeを実現する。

```
強制切断処理:
  1. users.tokens_invalid_before = NOW()  ← 全既存Access Token無効化
  2. UPDATE refresh_tokens SET revoked=TRUE, revoked_at=NOW()
     WHERE user_id=? AND revoked=FALSE    ← 全Refresh Token無効化

JWT検証ミドルウェア内の判定順序:
  1. JWT署名・有効期限チェック
  2. Redisブラックリスト照合（jti）→ ログアウト時の即時失効
  3. users.tokens_invalid_before 照合 → iat < tokens_invalid_before なら401
```

### 1.5 Axumミドルウェア実装方針

```rust
// api/middleware/auth.rs
use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{DecodingKey, Validation, Algorithm};

/// JWT認証ミドルウェア
/// - Authorization: Bearer <token> ヘッダーからJWTを抽出
/// - RS256公開鍵によるJWT署名検証
/// - Claims検証 (有効期限、Issuer、Audience)
/// - Redisブラックリスト照会（即時失効対応）
/// - Role情報をリクエストExtensionに挿入
pub async fn auth_middleware<B>(
    State(state): State<AppState>,
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    let token = extract_bearer_token(&req)?;
    let claims = state.auth_provider.validate_token(&token).await?;

    // Redisブラックリスト照会
    if state.token_blacklist.is_revoked(&claims.jti).await? {
        return Err(StatusCode::UNAUTHORIZED);
    }

    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// ロール認可ミドルウェア（ファクトリ関数）
pub fn require_role(allowed: &[Role]) -> impl Fn(...) -> ... {
    // Claimsからroleを取得し、allowed に含まれるか検証
}
```

### 1.6 Redis 設計

Redisをトークン管理とレート制限に使用する。

#### Redis用途一覧

| 用途 | Redisキー | TTL | 説明 |
|------|-----------|-----|------|
| Access Tokenブラックリスト | `blacklist:{jti}` | Access Token残存TTL (最大30分) | ログアウト・パスワード変更時の即時失効 |
| レート制限（ログイン） | `rate:login:{ip}` | 60秒 | 5回/分/IP |
| レート制限（API） | `rate:api:{user_id}` | 1秒 | 100回/秒/ユーザー |

#### トークンブラックリスト

```
# ログアウト時: Access Tokenの jti をブラックリストに追加
SET blacklist:{jti} 1 EX {remaining_ttl}

# リクエスト時: ブラックリスト照会
EXISTS blacklist:{jti}
```

- TTLはAccess Tokenの残存有効期限に設定（最大30分）。期限切れ後はJWT自体が無効なのでブラックリスト不要。
- **パスワード変更時**: 当該ユーザーの全Access Tokenを無効化するため、ユーザー単位のブラックリスト `blacklist:user:{user_id}` も併用する。

#### レート制限

| 対象 | 制限 | 方式 |
|------|------|------|
| `/auth/login` | 5回/分/IP | Redis INCR + EXPIRE (Sliding Window) |
| `/v1/*` 全般 | 100回/秒/ユーザー | Redis INCR + EXPIRE (Fixed Window) |

- Redis接続断時はフォールバックとしてインメモリカウンター（`tower-governor`）を使用し、可用性を維持する。

#### Redis接続設定

```bash
# .env
REDIS_URL=redis://127.0.0.1:6379/0
REDIS_POOL_SIZE=10
```

- **接続プール:** `bb8-redis` を使用。
- **Phase 2:** ec-demo共有のRedisクラスターに接続先を変更可能。

#### Redis障害時の振る舞い

| シナリオ | 振る舞い | 理由 |
|---------|---------|------|
| Redis接続断 | ブラックリスト照会を**スキップ**（JWT署名検証のみで認証） | 可用性優先 |
| Redis接続断 | レート制限を**インメモリにフォールバック** | サービス継続 |
| Redis復帰後 | 自動再接続（bb8-redisの再接続機構） | 運用介入不要 |

> [!WARNING]
> Redis障害中はトークンブラックリストが機能しないため、ログアウト済みトークンが最大30分有効になるリスクがある。本番環境ではRedisの高可用性（Sentinel / Cluster）を推奨。

### 1.7 M2M（サービス間）認証

Phase 1におけるサービス間通信（`SERVICE` ロール）は、運用簡略化のため**静的JWTトークン方式**を採用する。

#### 方式

| 項目 | 内容 |
|------|------|
| トークン種別 | 起動時に秘密鍵で署名した長寿命JWT（`role: SERVICE`）を生成 |
| 保存先 | 環境変数 (`SERVICE_TOKEN_SUBJECT`) から `sub` を取得し、起動時に自動生成 |
| 有効期限 | 24時間（定期的に再生成、またはcronで事前ローテーション） |
| DB永続化 | **不要**（`users` テーブルにダミーアカウントは作成しない） |
| Refresh Token | 不要（期限切れ時はサービス側で再取得） |

#### Claims例（SERVICE用JWT）

```json
{
  "sub": "inventory-service-client",
  "role": "SERVICE",
  "iss": "inventory-service",
  "aud": "inventory-api",
  "iat": 1740100000,
  "exp": 1740186400,
  "jti": "service-token-001",
  "kid": "inventory-service-key-001"
}
```

#### 緊急・強制失効手順

サービストークンの漏洩が疑われる場合、以下の手順で即時無効化を行う:

1. **鍵ローテーション**: `JWT_KEY_ID` を変更し、新しい `kid` で署名した鍵ペアに切り替え
2. **旧 `kid` の無効化**: `LocalRs256Provider` が旧 `kid` を拒否するよう設定更新
3. **サービス再起動**: 新しいトークンを自動生成

> [!IMPORTANT]
> 鍵ローテーションは全トークン（ユーザー・サービス双方）に影響するため、計画的な実行が必要。サービストークンのみの無効化が必要な場合は、Redis ブラックリスト `blacklist:user:{service_sub}` で対応する。

### 1.8 初期ユーザー

- 初回起動時に環境変数から管理者ユーザーを作成する。
- **作成条件:** `users` テーブルに `ADMIN` ロールのユーザーが1件も存在しない場合のみ作成する（デモデータ投入済み環境との競合を防止）。

```bash
# .env
ADMIN_USERNAME=admin
ADMIN_PASSWORD=<初期パスワード>

# RS256 鍵ファイルパス
JWT_PRIVATE_KEY_PATH=./keys/private.pem
JWT_PUBLIC_KEY_PATH=./keys/public.pem
JWT_KEY_ID=inventory-service-key-001

# Redis
REDIS_URL=redis://127.0.0.1:6379/0
REDIS_POOL_SIZE=10

# M2M サービス間通信
SERVICE_TOKEN_SUBJECT=inventory-service-client
```

### 1.9 Rustクレート依存

| クレート | 用途 | バージョン |
|---------|------|-----------|
| `jsonwebtoken` | JWT発行・検証 (RS256対応) | 9.x |
| `argon2` | パスワードハッシュ | 0.5.x |
| `redis` | Redisクライアント (ブラックリスト/レート制限) | 0.25.x |
| `bb8-redis` | Redis接続プール | 0.15.x |
| `tower-governor` | レート制限フォールバック (インメモリ) | 0.4.x |
| `uuid` | ユーザーID生成 | 1.x (既存) |
| `chrono` | 日時処理 | 0.4 (既存) |

> [!NOTE]
> `jsonwebtoken` クレートはRS256を標準サポートしており、`DecodingKey::from_rsa_pem()` / `EncodingKey::from_rsa_pem()` でPEMファイルから直接読み込み可能。追加のRSA依存クレートは不要。

---

## Phase 2: ec-demo マイクロサービス統合

### 2.1 概要

ec-demo（Java/Spring Boot + Spring Cloud Gateway）のAPIゲートウェイ経由で認証済みリクエストを受ける構成に移行する。
Inventory Service自体は**トークン検証のみ**を行い、ユーザー管理・トークン発行はec-demoの認証サービスに委譲する。

### 2.2 統合アーキテクチャ

```
┌──────────┐   ┌───────────────────┐   ┌──────────────────┐   ┌──────────────┐
│  Client  │──▶│ Spring Cloud      │──▶│ Inventory Service│──▶│    MySQL     │
│ (Browser │   │ Gateway           │   │ (Axum/Rust)      │   │              │
│  / App)  │   │                   │   │                  │   └──────────────┘
└──────────┘   │ ・認証フィルター  │   │ ・JWT検証のみ    │
               │ ・トークン発行    │   │ ・Role抽出       │
               │ ・ユーザー管理    │   │ ・認可チェック   │
               └───────────────────┘   └──────────────────┘
                        │
                        ▼
               ┌───────────────────┐
               │ Auth Service      │
               │ (Spring Security) │
               │ ・ユーザーDB      │
               │ ・JWT発行         │
               │ ・OAuth2/OIDC     │
               └───────────────────┘
```

### 2.3 移行設計

#### トークン検証の変更点

| 項目 | Phase 1 (単独) | Phase 2 (統合) |
|------|----------------|----------------|
| JWT発行者 | Inventory Service自体 | ec-demo Auth Service |
| 署名方式 | RS256 (自己発行鍵ペア) | RS256 (ec-demo発行鍵ペア) |
| 鍵管理 | ローカルPEMファイル | **JWKS エンドポイント** or 公開鍵配布 |
| ユーザー管理 | `users` テーブル (ローカル) | ec-demo Auth Service に委譲 |
| Claims形式 | カスタム | ec-demo標準に準拠 |
| Issuer (`iss`) | `inventory-service` | `ec-demo-auth` (統合先に合わせる) |

> [!TIP]
> Phase 1からRS256を採用しているため、Phase 2移行時は**署名アルゴリズムの変更が不要**。公開鍵の差し替え（またはJWKSエンドポイント設定）のみで対応可能。

#### サービス間通信の認証

| 方式 | 説明 | 採用 |
|------|------|------|
| **JWT伝播** | Gateway経由のJWTをそのまま転送 | ✓ Phase 2A |
| **mTLS** | 相互TLS認証 | Phase 2B検討 |
| Service Mesh (Istio) | サイドカーでのmTLS | Phase 3検討 |

### 2.4 設計方針: Phase移行を見据えた抽象化

Phase 1の時点で認証・認可ロジックを抽象化しておき、Phase 2移行時のコード変更を最小化する。

```rust
/// 認証プロバイダーのトレイト（Phase移行を見据えた抽象化）
#[async_trait]
pub trait AuthProvider: Send + Sync {
    /// トークンを検証し、Claimsを返す
    async fn validate_token(&self, token: &str) -> Result<AuthClaims, AuthError>;
}

/// Phase 1: ローカルRS256 JWT検証（自己発行鍵ペア）
pub struct LocalRs256Provider {
    decoding_key: DecodingKey,   // 公開鍵 (検証用)
    encoding_key: EncodingKey,   // 秘密鍵 (発行用)
    key_id: String,              // kid
    validation: Validation,      // iss, aud, exp検証設定
}

/// Phase 2: JWKS/外部公開鍵によるJWT検証
pub struct ExternalJwksProvider {
    jwks_url: String,             // ec-demo JWKS endpoint
    key_cache: Arc<RwLock<JwkSet>>, // キャッシュ済みJWKS
    cache_ttl: Duration,          // キャッシュ有効期間
}
```

```rust
/// 認可チェッカーのトレイト
pub trait Authorizer: Send + Sync {
    fn check_permission(
        &self,
        claims: &AuthClaims,
        required_role: &[Role],
    ) -> Result<(), AuthError>;
}
```

### 2.5 Phase 2移行時の変更範囲

| 変更箇所 | 変更内容 | 影響度 |
|----------|---------|--------|
| `AuthProvider` 実装 | `LocalRs256Provider` → `ExternalJwksProvider` | 低（差し替えのみ） |
| `config/settings.rs` | JWKS URL追加（PEMパスは削除可） | 低 |
| 署名アルゴリズム | **変更なし (RS256のまま)** | **なし** |
| `users` テーブル | 廃止 or 読み取り専用キャッシュ | 中 |
| `refresh_tokens` テーブル | 廃止 | 低 |
| `/auth/*` エンドポイント | 廃止（Gateway側に委譲） | 低 |
| Redis障害時の振る舞い | 変更あり: Phase 1(スキップ) → **Phase 2(Fail-Closed)** | 中 |
| Redis | ec-demo共有Redisに接続先変更（ブラックリスト/レート制限は継続利用） | 低 |
| ミドルウェア | 変更なし（`AuthProvider`差し替えで対応） | なし |
| 認可ロジック | Role名のマッピング調整のみ | 低 |

### 2.6 ec-demo Claims マッピング

ec-demo（Spring Security）のJWT Claimsと在庫サービスのRoleを対応付ける。

```json
// ec-demo のJWT Claims 例
{
  "sub": "user-uuid",
  "username": "shop_admin",
  "authorities": ["ROLE_ADMIN", "ROLE_INVENTORY_MANAGE"],
  "iss": "ec-demo-auth",
  "exp": 1740101800
}
```

| ec-demo authority | Inventory Role |
|-------------------|----------------|
| `ROLE_ADMIN` | `ADMIN` |
| `ROLE_INVENTORY_MANAGE` | `OPERATOR` |
| `ROLE_INVENTORY_VIEW` | `VIEWER` |
| (サービス間JWT) | `SERVICE` |

---

## セキュリティ考慮事項

### 共通（Phase 1/2）

| 項目 | 対策 |
|------|------|
| HTTPS | 必須（Phase 1: リバースプロキシ、Phase 2: Gateway） |
| RSA秘密鍵保護 | ファイルパーミッション600、Kubernetes Secret / Volume Mount |
| 公開鍵配布 | Phase 2ではJWKSエンドポイント経由で自動配布 |
| 鍵ローテーション | `kid` によるマルチキーサポート（Phase 1から対応済み） |
| トークン即時失効 | Redisブラックリストによるログアウト・パスワード変更時の即時無効化 |
| トークン窃取 | 短い有効期限 (30分)、Refresh Token Rotation |
| ブルートフォース | Redis分散レート制限 (`/auth/login`: 5回/分/IP) |
| パスワード保存 | Argon2id（平文保存禁止） |
| CORS | 許可ドメインの制限 (tower-http) |
| SQLインジェクション | SeaORMのパラメータバインディング |
| Redis通信 | パスワード認証 (`requirepass`)、本番環境ではTLS対応を推奨 |

### Phase 2追加

| 項目 | 対策 |
|------|------|
| サービス間通信 | JWT伝播 + 内部ネットワーク制限 |
| 鍵管理移行 | ローカルPEM → JWKSエンドポイントへの切替 |
| 信頼境界 | Gateway以外からの直接アクセスを遮断 |
| Redis障害時 | **Fail-Closed**: ブラックリスト照会不能時は認証拒否 (401)。Phase 1の「スキップ（Fail-Open）」からセキュリティ優先に変更 |
| Redis高可用性 | Sentinel / Cluster 構成を必須とし、Fail-Closed運用時のサービス停止リスクを最小化 |

---

## 今後の検討課題

1. **OAuth2/OIDC対応**: Phase 2でec-demoがOIDC Providerとなる場合のフロー
2. **mTLS**: サービスメッシュ (Istio) 導入時の相互TLS
3. **API Key認証**: 外部パートナー連携時のAPIキー方式
4. **監査ログ**: 認証イベント（ログイン成功/失敗）の記録方式
5. **多要素認証 (MFA)**: 管理者向けのTOTP等

---

## 代替案の検討

### 代替案1: APIキー認証のみ（Phase 1）
- **メリット:** 実装が極めてシンプル。サービス間通信には十分。
- **デメリット:** 管理画面のユーザー認証に不向き。ロール管理が困難。
- **判断:** 管理画面（Frontend）が存在するため、JWT + RBACを採用。

### 代替案2: OAuth2/OIDC（Phase 1）
- **メリット:** 標準仕様に準拠。外部IdP連携が容易。
- **デメリット:** 単独稼働のMVPには過剰。Authorization Serverの構築が必要。
- **判断:** Phase 1では自己完結型JWTとし、Phase 2でOIDC対応を検討。

### 代替案3: HS256（Phase 1のみ簡易方式）
- **メリット:** 鍵管理が単純（環境変数1つ）。実装工数がやや少ない。
- **デメリット:** 共有鍵方式のため鍵漏洩リスクが高い。Phase 2でRS256移行が必要。全サービスに同一秘密鍵の配布が必要。
- **判断:** Phase 2移行コスト削減と商用水準のセキュリティを優先し、**Phase 1からRS256を採用**。`jsonwebtoken`クレートがRS256を標準サポートしており、追加実装コストは最小限。

---

## 改訂履歴

| 日付 | 変更内容 |
|------|---------|
| 2026-02-21 | 初版作成（Phase 1/Phase 2 認証・認可設計、ADR-005として作成後ADR-009にリネーム） |
| 2026-02-21 | Phase 1をRS256（商用方式）に変更。HS256は代替案へ移動 |
| 2026-02-21 | Redis追加（トークンブラックリスト、分散レート制限、障害時フォールバック） |
| 2026-02-21 | QA反映: Refresh Token猶予期間、Phase 2 Fail-Closed化、M2M静的トークン方針の明記 |
| 2026-02-22 | QA(Q3)反映: `refresh_tokens.revoked_at` カラム追加、Grace Period判定ロジック明記 |
| 2026-02-22 | QA(Q8)反映: `users.tokens_invalid_before` カラム追加、全セッション強制切断実装方針追記 |
| 2026-02-22 | QA(Q10)反映: ADR-005（旧ドラフト）をSupersededとし、ADR-009を正本として統一 |
