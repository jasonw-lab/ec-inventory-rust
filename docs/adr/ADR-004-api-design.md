# ADR-004 API設計詳細

## メタデータ
- **ステータス:** 承認済み
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (Axum/REST), ADR-003 (Data Model)

## コンテキスト
在庫管理サービスの外部インターフェース（API）の詳細仕様を定義する。
他のマイクロサービス（Order, Payment等）からの利用を想定し、使いやすさ、整合性、エラーハンドリングの標準化が必要である。

## 決定事項

### 1. プロトコルとフォーマット
- **プロトコル:** HTTP/1.1
- **フォーマット:** JSON
- **URIプレフィックス:** `/v1` (破壊的変更時は `/v2` を並行稼働し段階移行)
- **認証:** Phase 1ではAPI Gateway/Sidecarでの認証を前提とし、App層での検証は行わない。

### 2. エンドポイント定義

#### 2.1 在庫減算 (Decrease)
在庫を確保（消費）する。

- **Method:** `POST`
- **URI:** `/v1/inventory/decrease`
- **Request Body:**
  ```json
  {
    "operation_id": "uuid-string", // 必須: [A-Za-z0-9-], max 128
    "sku_id": 12345,               // 必須: 正の整数
    "quantity": 1                  // 必須: 正の整数
  }
  ```
- **Response:**
  - `200 OK`: 成功 (または既処理の成功)
    ```json
    {
      "operation_id": "uuid-string",
      "sku_id": 12345,
      "result": "APPLIED",          // or "ALREADY_PROCESSED"
      "current_quantity": 99,       // 最新在庫数
      "processed_at": "2026-02-05T..."
    }
    ```
  - `400 Bad Request`: バリデーションエラー, ID不整合
  - `409 Conflict`: 並行更新競合 (`CONCURRENCY_CONFLICT`) -> **リトライ推奨**
  - `422 Unprocessable Entity`: 在庫不足 (`INSUFFICIENT_STOCK`) -> **リトライ不可**
  - `500 Internal Server Error`: サーバー内部エラー

#### 2.2 在庫補償 (Compensate)
減算処理を取り消す（在庫を戻す）。

- **Method:** `POST`
- **URI:** `/v1/inventory/compensate`
- **Request Body:**
  ```json
  {
    "operation_id": "compensate-uuid",      // 必須: この補償自体のID
    "target_operation_id": "decrease-uuid", // 必須: 取り消す減算のID
    "sku_id": 12345,                        // 必須: 検証用
    "quantity": 1                           // 必須: 対象減算量以下であること
  }
  ```
- **Response:**
  - `200 OK`: 成功
  - `422 Unprocessable Entity`: 過剰補償 (対象減算量より多い)

#### 2.3 在庫照会 (Get)
- **Method:** `GET`
- **URI:** `/v1/inventory/{sku_id}`
- **Response Headers:** `Cache-Control: no-store, no-cache` (厳密な整合性のためキャッシュ禁止)
- **Response:**
  - `200 OK`:
    ```json
    {
      "sku_id": 12345,
      "quantity": 100,
      "last_updated_at": "2026-02-05T..."
    }
    ```
  - `404 Not Found`: 指定されたSKUが存在しない

#### 2.4 ヘルスチェック
- **Liveness:** `GET /health` -> `200 OK` (App起動確認)
- **Readiness:** `GET /ready` -> `200 OK` (DB接続確認)

### 3. エラーレスポンス形式
独自のシンプルエラー構造を採用する。

```json
{
  "error": {
    "code": "INSUFFICIENT_STOCK",
    "message": "在庫が不足しています",
    "details": {
      "requested": 5,
      "available": 2
    }
  }
}
```

- **主なエラーコード:**
    - `VALIDATION_ERROR`: `400`
    - `OPERATION_ID_MISMATCH`: `400` (同一IDでパラメータ不一致)
    - `CONCURRENCY_CONFLICT`: `409` (楽観/悲観ロック失敗)
    - `INSUFFICIENT_STOCK`: `422`
    - `EXCESSIVE_COMPENSATION`: `422`
    - `INTERNAL_ERROR`: `500`

### 4. クライアントリトライ指針
- `409 Conflict` および `503 Service Unavailable` はリトライ可能。
- **推奨戦略:** Exponential Backoff + Jitter
- **最大試行:** 3回推奨

### 5. ロックと整合性
- 更新系は **ADR-001/006** に従い `REPEATABLE READ` + 悲観ロックで実行される。

## 今後の検討課題
- **一括操作API:** 現状は単一SKUのみだが、将来的に `/v1/inventory/batch/decrease` などが必要になる可能性がある。
