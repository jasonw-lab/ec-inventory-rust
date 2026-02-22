# API設計書 - 在庫管理API（公開API）

> 更新日: 2026-02-22  
> 対象: サービス間通信用在庫操作API  
> 対応要件: requirements.md §4  
> 対応ADR: ADR-004 API設計詳細

---

## 1. 概要

サービス間通信（Order Service, Payment Service 等）で使用する在庫操作APIの詳細設計。  
在庫の減算（Decrease）、補償（Compensate）、照会（Get）の3つのエンドポイントを提供する。

**URIプレフィックス:** `/v1/inventory`

---

## 2. エンドポイント一覧

| # | メソッド | エンドポイント | 概要 | 認証 |
|---|---------|--------------|------|------|
| INV-01 | `POST` | `/v1/inventory/decrease` | 在庫減算 | 必要 (ADMIN/OPERATOR/SERVICE) |
| INV-02 | `POST` | `/v1/inventory/compensate` | 在庫補償 | 必要 (ADMIN/OPERATOR/SERVICE) |
| INV-03 | `GET` | `/v1/inventory/{sku_id}` | 在庫照会 | 必要 (全ロール) |

---

## 3. INV-01: 在庫減算 (Decrease)

### 3.1 概要

注文確定（または確保）に相当する在庫減算を行う。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/v1/inventory/decrease` |
| **冪等性** | `operation_id` による冪等保証 |
| **権限** | ADMIN, OPERATOR, SERVICE |

### 3.2 リクエスト

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Content-Type` | ✓ | `application/json` |
| `Authorization` | ✓ | `Bearer <access_token>` |

**ボディ:**

```json
{
  "operation_id": "550e8400-e29b-41d4-a716-446655440000",
  "sku_id": 10001,
  "quantity": 2
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `operation_id` | string | ✓ | 1〜128文字、`[A-Za-z0-9-]` のみ |
| `sku_id` | integer (u64) | ✓ | 正の整数（1〜18,446,744,073,709,551,615） |
| `quantity` | integer (i32) | ✓ | 正の整数（1〜2,147,483,647） |

### 3.3 レスポンス

#### 成功 — `200 OK`

初回処理成功時:

```json
{
  "operation_id": "550e8400-e29b-41d4-a716-446655440000",
  "sku_id": 10001,
  "result": "APPLIED",
  "current_quantity": 98,
  "processed_at": "2026-02-22T10:00:00Z"
}
```

冪等リクエスト（既処理の再送）:

```json
{
  "operation_id": "550e8400-e29b-41d4-a716-446655440000",
  "sku_id": 10001,
  "result": "ALREADY_PROCESSED",
  "current_quantity": 98,
  "processed_at": "2026-02-22T10:00:00Z"
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `operation_id` | string | リクエストのoperation_id |
| `sku_id` | integer | 対象SKU ID |
| `result` | string | `APPLIED` (初回処理) / `ALREADY_PROCESSED` (既処理) |
| `current_quantity` | integer | 処理後の在庫数 |
| `processed_at` | string (ISO 8601) | 処理日時 |

#### エラー — `400 Bad Request`

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "入力値が不正です",
    "details": {
      "field": "quantity",
      "reason": "正の整数を指定してください"
    }
  }
}
```

```json
{
  "error": {
    "code": "OPERATION_ID_MISMATCH",
    "message": "同一operation_idで異なるパラメータが送信されました",
    "details": {
      "operation_id": "550e8400-e29b-41d4-a716-446655440000",
      "original_operation_type": "DECREASE",
      "original_sku_id": 10001,
      "original_quantity": 2
    }
  }
}
```

#### エラー — `404 Not Found`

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

#### エラー — `409 Conflict`（リトライ推奨）

```json
{
  "error": {
    "code": "CONCURRENCY_CONFLICT",
    "message": "並行操作が競合しました。再試行してください"
  }
}
```

#### エラー — `422 Unprocessable Entity`（リトライ不可）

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

### 3.4 処理フロー

```
[リクエスト受信]
  ↓
[バリデーション] → 失敗 → 400 VALIDATION_ERROR
  ↓
[operation_id 照会]
  ├─ 既存(同一パラメータ) → 200 ALREADY_PROCESSED
  ├─ 既存(異なるパラメータ) → 400 OPERATION_ID_MISMATCH
  └─ 新規 → 続行
       ↓
[SKU存在確認] → 不存在 → 404 NOT_FOUND
  ↓
[SELECT ... FOR UPDATE (悲観ロック)]
  ↓
[在庫数チェック] → 不足 → 422 INSUFFICIENT_STOCK
  ↓
[在庫更新 + idempotency記録 + ledger記録] (トランザクション内)
  ↓
[200 APPLIED]
```

### 3.5 注意事項

- 同一SKUへの同時更新でも売り越し（在庫が負になる状態）を発生させない
- `REPEATABLE READ` + 悲観ロック (`SELECT ... FOR UPDATE`) で整合性を保証
- `operation_id` による冪等性は最低7日間保証

---

## 4. INV-02: 在庫補償 (Compensate)

### 4.1 概要

減算済み在庫を取り消して戻す（キャンセル/失敗補償）。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/v1/inventory/compensate` |
| **冪等性** | `operation_id` による冪等保証 |
| **権限** | ADMIN, OPERATOR, SERVICE |

### 4.2 リクエスト

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Content-Type` | ✓ | `application/json` |
| `Authorization` | ✓ | `Bearer <access_token>` |

**ボディ:**

```json
{
  "operation_id": "comp-660e8400-e29b-41d4-a716-446655440001",
  "target_operation_id": "550e8400-e29b-41d4-a716-446655440000",
  "sku_id": 10001,
  "quantity": 2
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `operation_id` | string | ✓ | この補償自体のID。1〜128文字、`[A-Za-z0-9-]` |
| `target_operation_id` | string | ✓ | 取り消す減算のoperation_id |
| `sku_id` | integer (u64) | ✓ | 検証用。対象減算のsku_idと一致する必要あり |
| `quantity` | integer (i32) | ✓ | 対象減算のquantity以下であること |

### 4.3 レスポンス

#### 成功 — `200 OK`

```json
{
  "operation_id": "comp-660e8400-e29b-41d4-a716-446655440001",
  "target_operation_id": "550e8400-e29b-41d4-a716-446655440000",
  "sku_id": 10001,
  "result": "APPLIED",
  "current_quantity": 100,
  "processed_at": "2026-02-22T11:00:00Z"
}
```

#### エラー — `400 Bad Request`

| エラーコード | 条件 |
|-------------|------|
| `VALIDATION_ERROR` | 入力値バリデーション失敗 |
| `OPERATION_ID_MISMATCH` | 同一operation_idで異なるパラメータ |

#### エラー — `404 Not Found`

| エラーコード | 条件 |
|-------------|------|
| `NOT_FOUND` | target_operation_idに対応する減算が存在しない |

#### エラー — `422 Unprocessable Entity`

```json
{
  "error": {
    "code": "EXCESSIVE_COMPENSATION",
    "message": "補償量が対象減算量を超えています",
    "details": {
      "target_operation_id": "550e8400-e29b-41d4-a716-446655440000",
      "original_quantity": 2,
      "requested_compensation": 5
    }
  }
}
```

```json
{
  "error": {
    "code": "QUANTITY_OVERFLOW",
    "message": "補償により在庫数が上限を超えます",
    "details": {
      "sku_id": 10001,
      "current_quantity": 2147483640,
      "compensation_quantity": 10,
      "max_quantity": 2147483647
    }
  }
}
```

### 4.4 処理フロー

```
[リクエスト受信]
  ↓
[バリデーション] → 失敗 → 400 VALIDATION_ERROR
  ↓
[operation_id 照会]
  ├─ 既存(同一パラメータ) → 200 ALREADY_PROCESSED
  ├─ 既存(異なるパラメータ) → 400 OPERATION_ID_MISMATCH
  └─ 新規 → 続行
       ↓
[target_operation_id 検証]
  ├─ 不存在 → 404 NOT_FOUND
  └─ 存在 → 続行
       ↓
[sku_id 整合性検証] → 不一致 → 400 VALIDATION_ERROR
  ↓
[quantity 検証] → 減算量超過 → 422 EXCESSIVE_COMPENSATION
  ↓
[在庫上限チェック] → 超過 → 422 QUANTITY_OVERFLOW
  ↓
[在庫更新 + idempotency記録 + ledger記録] (トランザクション内)
  ↓
[200 APPLIED]
```

### 4.5 注意事項

- 補償は「特定の減算を取り消す」目的に限定（汎用加算は対象外）
- 二重補償による過剰増加を発生させない（冪等性保証）
- 補償も冪等であり、同一 `operation_id` での再送は安全

---

## 5. INV-03: 在庫照会 (Get)

### 5.1 概要

対象SKUの現在の在庫数（販売可能在庫）を返す。

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/v1/inventory/{sku_id}` |
| **冪等性** | 参照系のため不要 |
| **権限** | ADMIN, OPERATOR, VIEWER, SERVICE |

### 5.2 リクエスト

**パスパラメータ:**

| パラメータ | 型 | 説明 |
|-----------|------|------|
| `sku_id` | integer (u64) | SKU ID (正の整数) |

**ヘッダー:**

| ヘッダー | 必須 | 値 |
|---------|:---:|-----|
| `Authorization` | ✓ | `Bearer <access_token>` |

### 5.3 レスポンス

**レスポンスヘッダー:**

| ヘッダー | 値 |
|---------|-----|
| `Cache-Control` | `no-store, no-cache` |

#### 成功 — `200 OK`

```json
{
  "sku_id": 10001,
  "quantity": 100,
  "last_updated_at": "2026-02-22T10:00:00Z"
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `sku_id` | integer | SKU ID |
| `quantity` | integer | 現在の在庫数（販売可能在庫） |
| `last_updated_at` | string (ISO 8601) | 最終更新日時 |

#### エラー — `404 Not Found`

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

### 5.4 注意事項

- 強い整合性（read-after-write）を満たす
- 直前に成功した減算/補償の結果が即座に反映される
- キャッシュ禁止（`Cache-Control: no-store, no-cache`）

---

## 6. データモデル参照

### 6.1 関連テーブル

| テーブル | 用途 | スキーマ |
|---------|------|---------|
| `inventory_items` | SKU別在庫数 | `docs/db/inventory_v0.1.sql` |
| `operation_idempotency` | 冪等性判定 | `docs/db/inventory_v0.1.sql` |
| `inventory_ledger` | 監査ログ | `docs/db/inventory_v0.1.sql` |

### 6.2 冪等性レコード

変更系API実行時に `operation_idempotency` テーブルに以下を記録:

| カラム | 説明 |
|--------|------|
| `operation_id` | リクエストのoperation_id |
| `sku_id` | 対象SKU |
| `operation_type` | `DECREASE` / `COMPENSATE` |
| `quantity` | リクエスト数量 |
| `target_operation_id` | 補償時のみ: 取消対象のoperation_id |
| `status` | `APPLIED` / `FAILED` / `SKIPPED` |
| `error_code` | 失敗時のエラーコード |
| `error_message` | 失敗時のエラーメッセージ |

### 6.3 監査ログ（台帳）

変更系API成功時に `inventory_ledger` テーブルに以下を記録:

| カラム | 説明 |
|--------|------|
| `operation_id` | リクエストのoperation_id |
| `target_operation_id` | 補償時のみ: 取消対象のoperation_id |
| `sku_id` | 対象SKU |
| `operation_type` | `DECREASE` / `COMPENSATE` |
| `change_amount` | 変動量（減算: 負数、補償: 正数） |
| `before_quantity` | 操作前の在庫数 |
| `after_quantity` | 操作後の在庫数 |
| `reason` | 操作理由（手動調整時のみ） |

---

## 7. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API共通仕様 | [api-common.md](./api-common.md) |
| API一覧 | [api-index.md](./api-index.md) |
| ADR-004 API設計詳細 | [../../adr/ADR-004-api-design.md](../../adr/ADR-004-api-design.md) |
| 要件定義書 §4 | [../requirements.md](../requirements.md) |
| DBスキーマ | [../../db/inventory_v0.1.sql](../../db/inventory_v0.1.sql) |

---

## 8. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成（ADR-004の内容を詳細化） |
