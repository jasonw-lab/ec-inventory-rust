# API設計書 - 共通仕様

> 更新日: 2026-02-22  
> 対象: 在庫管理サービス全API共通

---

## 1. プロトコルとフォーマット

| 項目 | 仕様 |
|------|------|
| プロトコル | HTTP/1.1 |
| フォーマット | JSON (`Content-Type: application/json`) |
| 文字コード | UTF-8 |
| URIプレフィックス | `/v1`（公開API・ユーザー管理API）、`/admin`（管理画面API）、`/auth`（認証API） |
| バージョニング | URIパスに `/v1` を含める。破壊的変更時は `/v2` を並行稼働し段階移行 |

> **参照**: ADR-004 §1

---

## 2. 認証・認可

### 2.1 認証方式

| 項目 | 仕様 |
|------|------|
| 方式 | JWT Bearer Token |
| アルゴリズム | RS256 (RSA-SHA256) |
| ヘッダー形式 | `Authorization: Bearer <access_token>` |
| Access Token有効期限 | 30分 |
| Refresh Token有効期限 | 7日 |

### 2.2 認証不要エンドポイント

以下のエンドポイントは認証ヘッダーが不要:

| エンドポイント | 備考 |
|---------------|------|
| `POST /auth/login` | ログイン |
| `POST /auth/refresh` | トークンリフレッシュ |
| `GET /health` | Liveness Probe |
| `GET /ready` | Readiness Probe |

### 2.3 ロール一覧

| ロール | 説明 |
|--------|------|
| `ADMIN` | 管理者 — 全操作（ユーザー管理含む） |
| `OPERATOR` | 運用担当 — 在庫操作・照会・監査ログ閲覧 |
| `VIEWER` | 閲覧者 — 在庫照会のみ |
| `SERVICE` | サービス間通信 — API全操作（ユーザー管理除外） |

> **参照**: ADR-009 §1.2 (Q10対応 2026-02-22: ADR-005旧ドラフトからADR-009正本へ統一)

---

## 3. リクエスト共通仕様

### 3.1 リクエストヘッダー

| ヘッダー | 必須 | 説明 |
|---------|:---:|------|
| `Content-Type` | ✓ (POST/PUT) | `application/json`（ファイルアップロード時は `multipart/form-data`） |
| `Authorization` | ✓ (認証必要API) | `Bearer <access_token>` |
| `Accept` | - | `application/json`（省略時も JSON を返却） |

### 3.2 ページネーション（GET 一覧系）

一覧取得APIは統一されたページネーションパラメータを使用する。

**クエリパラメータ:**

| パラメータ | 型 | デフォルト | 説明 |
|-----------|------|----------|------|
| `page` | integer | `1` | ページ番号（1始まり） |
| `per_page` | integer | `20` | 1ページあたりの件数 |

**per_page の選択肢:** `10`, `20`, `50`, `100`

**レスポンスのページネーション構造:**

```json
{
  "items": [...],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_items": 1234,
    "total_pages": 62
  }
}
```

### 3.3 日時形式

| 項目 | 形式 |
|------|------|
| リクエスト | ISO 8601 (`2026-02-22T10:00:00Z`) |
| レスポンス | ISO 8601 UTC (`2026-02-22T10:00:00Z`) |
| マイクロ秒精度 | `2026-02-22T10:00:00.123456Z`（冪等性レコード等） |

---

## 4. レスポンス共通仕様

### 4.1 成功レスポンス

| HTTPコード | 意味 | 用途 |
|-----------|------|------|
| `200 OK` | 成功 | 取得・更新成功、冪等リクエストの既処理成功 |
| `201 Created` | 作成成功 | リソース新規作成時 |
| `204 No Content` | 成功（本文なし） | 削除成功時 |

### 4.2 レスポンスヘッダー

| ヘッダー | 条件 | 値 |
|---------|------|-----|
| `Content-Type` | 常時 | `application/json; charset=utf-8` |
| `Cache-Control` | 在庫照会API | `no-store, no-cache`（整合性のためキャッシュ禁止） |
| `Retry-After` | 429レスポンス時 | 待機秒数（例: `45`） |

---

## 5. エラーレスポンス形式

### 5.1 エラーボディ構造

全APIで統一されたエラーレスポンス構造を使用する。

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "人間が読めるエラーメッセージ",
    "details": {
      // エラー種別に応じた追加情報（任意）
    }
  }
}
```

### 5.2 エラーコード一覧

#### 5.2.1 バリデーションエラー (`400 Bad Request`)

| エラーコード | 説明 | details例 |
|-------------|------|----------|
| `VALIDATION_ERROR` | 入力値バリデーション失敗 | `{"field": "quantity", "reason": "正の整数を指定してください"}` |
| `OPERATION_ID_MISMATCH` | 同一operation_idで異なるパラメータ | `{"expected_sku_id": 10001, "received_sku_id": 10002}` |

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "入力値が不正です",
    "details": {
      "field": "quantity",
      "reason": "正の整数を指定してください",
      "received": -1
    }
  }
}
```

#### 5.2.2 認証エラー (`401 Unauthorized`)

| エラーコード | 説明 |
|-------------|------|
| `INVALID_CREDENTIALS` | ユーザー名またはパスワードが不正（ログイン時） |
| `CURRENT_PASSWORD_INVALID` | 現在のパスワードが不正（パスワード変更時） |
| `TOKEN_EXPIRED` | Access Tokenの有効期限切れ |
| `TOKEN_INVALID` | トークンの署名検証失敗・形式不正 |
| `TOKEN_REVOKED` | ブラックリスト登録済みトークン |

```json
{
  "error": {
    "code": "INVALID_CREDENTIALS",
    "message": "ユーザー名またはパスワードが正しくありません"
  }
}
```

> **注**: セキュリティ上、ユーザー名の存在有無は開示しない。401のメッセージは常に同一。
> **Q12対応 (2026-02-22):** `CURRENT_PASSWORD_INVALID` は `PUT /v1/admin/users/me/password`（自分のパスワード変更）専用。ログイン時の `INVALID_CREDENTIALS` と混同しないよう分離した。

#### 5.2.3 認可エラー (`403 Forbidden`)

| エラーコード | 説明 |
|-------------|------|
| `FORBIDDEN` | 権限不足 |
| `ACCOUNT_DISABLED` | アカウントが無効化されている |

```json
{
  "error": {
    "code": "FORBIDDEN",
    "message": "この操作を行う権限がありません"
  }
}
```

#### 5.2.4 リソース未存在 (`404 Not Found`)

| エラーコード | 説明 |
|-------------|------|
| `NOT_FOUND` | 指定されたリソースが存在しない |

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "指定されたSKUが見つかりません",
    "details": {
      "sku_id": 99999
    }
  }
}
```

#### 5.2.5 競合エラー (`409 Conflict`)

| エラーコード | 説明 | リトライ |
|-------------|------|---------|
| `CONCURRENCY_CONFLICT` | 楽観/悲観ロック失敗 | ✓ 推奨 |
| `RESOURCE_CONFLICT` | 在庫が他ユーザーにより更新された | ✓ 再読込 |

```json
{
  "error": {
    "code": "CONCURRENCY_CONFLICT",
    "message": "並行操作が競合しました。再試行してください"
  }
}
```

#### 5.2.6 業務エラー (`422 Unprocessable Entity`)

| エラーコード | 説明 | リトライ |
|-------------|------|---------|
| `INSUFFICIENT_STOCK` | 在庫不足 | ✗ 不可 |
| `EXCESSIVE_COMPENSATION` | 過剰補償（減算量超過） | ✗ 不可 |
| `QUANTITY_OVERFLOW` | 補償により在庫上限超過 | ✗ 不可 |
| `DUPLICATE_USERNAME` | ユーザー名が既に使用されている | ✗ 不可 |
| `SELF_ROLE_CHANGE` | 自分自身のロール変更は不可 | ✗ 不可 |
| `SELF_DEACTIVATION` | 自分自身の無効化は不可 | ✗ 不可 |
| `LAST_ADMIN_DEACTIVATION` | 最後の管理者ユーザーの無効化は不可 | ✗ 不可 |
| `SERVICE_ROLE_READONLY` | SERVICEロールのユーザーは編集不可 | ✗ 不可 |

> **Q9対応 (2026-02-22):** ユーザー管理系の422エラーコードを共通エラーコード表に統合。各APIは共通コード表に定義されたコードのみを使用し、独自コードは原則禁止とする。

```json
{
  "error": {
    "code": "INSUFFICIENT_STOCK",
    "message": "在庫が不足しています",
    "details": {
      "sku_id": 10001,
      "requested": 5,
      "available": 2
    }
  }
}
```

#### 5.2.7 レート制限 (`429 Too Many Requests`)

| エラーコード | 説明 |
|-------------|------|
| `RATE_LIMIT_EXCEEDED` | リクエスト頻度が上限超過 |

```json
{
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "リクエストが多すぎます。しばらくしてから再試行してください"
  }
}
```

**レスポンスヘッダー:** `Retry-After: 45`（秒数）

#### 5.2.8 サーバーエラー (`500 Internal Server Error`)

| エラーコード | 説明 |
|-------------|------|
| `INTERNAL_ERROR` | サーバー内部エラー |

```json
{
  "error": {
    "code": "INTERNAL_ERROR",
    "message": "システムエラーが発生しました。時間をおいて再試行してください"
  }
}
```

### 5.3 HTTPステータスコード一覧

| ステータス | 用途 | リトライ |
|-----------|------|---------|
| `200` | 成功 | - |
| `201` | 作成成功 | - |
| `400` | バリデーションエラー | ✗ |
| `401` | 認証エラー | ✗（トークンリフレッシュ後リトライ） |
| `403` | 認可エラー | ✗ |
| `404` | リソース未存在 | ✗ |
| `409` | 競合（ロック失敗） | ✓ Exponential Backoff |
| `422` | 業務エラー（在庫不足等） | ✗ |
| `429` | レート制限超過 | ✓ `Retry-After`ヘッダー参照 |
| `500` | サーバー内部エラー | ✓ |
| `503` | サービス利用不可 | ✓ Exponential Backoff |

---

## 6. レート制限

| 対象 | 制限 | キー | 方式 |
|------|------|------|------|
| `/auth/login` | 5回/分 | IP アドレス | Redis Sliding Window |
| `/v1/*` 全般 | 100回/秒 | ユーザーID | Redis Fixed Window |

- 429レスポンス時は `Retry-After` ヘッダーに待機秒数を設定
- Redis接続断時はインメモリカウンター（`tower-governor`）にフォールバック

> **参照**: ADR-009 §1.6

---

## 7. クライアントリトライ指針

| HTTPコード | リトライ可否 | 推奨方式 |
|-----------|:-----------:|---------|
| `409 Conflict` | ✓ | Exponential Backoff + Jitter |
| `429 Too Many Requests` | ✓ | `Retry-After` ヘッダー値を待機 |
| `500 Internal Server Error` | ✓ | Exponential Backoff + Jitter |
| `503 Service Unavailable` | ✓ | Exponential Backoff + Jitter |
| それ以外 | ✗ | - |

**推奨戦略:**
- **Exponential Backoff**: 初回100ms → 200ms → 400ms
- **Jitter**: ±50ms（サンダリングハードを防止）
- **最大試行回数**: 3回

---

## 8. 冪等性

### 8.1 対象API

変更系APIは `operation_id` による冪等性を保証する。

| API | 冪等性パラメータ |
|-----|----------------|
| `POST /v1/inventory/decrease` | `operation_id` (リクエストボディ) |
| `POST /v1/inventory/compensate` | `operation_id` (リクエストボディ) |
| `POST /admin/inventory/{sku_id}/adjustments` | 自動生成 (`adj-{UUID}`) |

### 8.2 冪等性の動作

| ケース | レスポンス |
|--------|----------|
| 初回リクエスト | 通常処理 → `200 OK` (`result: "APPLIED"`) |
| 同一operation_idの再送 | 在庫変更なし → `200 OK` (`result: "ALREADY_PROCESSED"`) |
| 同一operation_idで異なるパラメータ | `400 Bad Request` (`OPERATION_ID_MISMATCH`) |

### 8.3 保証期間

- 最低 **7日間** 保証（`operation_idempotency` テーブルで管理）
- 7日経過後のクリーンアップ方式はADRで決定

> **参照**: 要件定義書 §4.1

---

## 9. ヘルスチェックAPI

### 9.1 GET `/health` — Liveness Probe

アプリケーションが起動しているかを確認する。

**レスポンス:**

```json
// 200 OK
{
  "status": "ok"
}
```

### 9.2 GET `/ready` — Readiness Probe

データベース接続を含むサービス準備状態を確認する。

**レスポンス:**

```json
// 200 OK
{
  "status": "ready",
  "checks": {
    "database": "ok",
    "redis": "ok"
  }
}

// 503 Service Unavailable
{
  "status": "not_ready",
  "checks": {
    "database": "ok",
    "redis": "error"
  }
}
```

---

## 10. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API一覧 | [api-index.md](./api-index.md) |
| ADR-004 API設計詳細 | [../../adr/ADR-004-api-design.md](../../adr/ADR-004-api-design.md) |
| ADR-009 認証・認可設計（正本） | [../../adr/ADR-009-authentication-authorization.md](../../adr/ADR-009-authentication-authorization.md) |
| 要件定義書 | [../requirements.md](../requirements.md) |

---

## 11. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成 |
| 2026-02-22 | 1.1 | QA対応: CURRENT_PASSWORD_INVALID追加(Q12), ユーザー管理系422コード追加(Q9), ADR参照統一(Q7) |
