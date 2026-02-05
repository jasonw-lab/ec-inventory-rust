# ADR-004 API設計詳細

## メタデータ
- **ステータス:** 提案中
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (Axum/REST), ADR-003 (Data Model)

## コンテキスト
在庫管理サービスの外部インターフェース（API）の詳細仕様を定義する。
他のマイクロサービス（Order, Payment等）からの利用を想定し、使いやすさ、整合性、エラーハンドリングの標準化が必要である。

## 決定事項

### 1. プロトコルとフォーマット
- **プロトコル:** HTTP/1.1 (将来的に HTTP/2 対応も可)
- **フォーマット:** JSON
- **URIプレフィックス:** `/v1` を採用しバージョニングを行う。

### 2. エンドポイント定義

#### 2.1 在庫減算 (Decrease)
在庫を確保（消費）する。

- **Method:** `POST`
- **URI:** `/v1/inventory/decrease`
- **Request Body:**
  ```json
  {
    "operation_id": "uuid-string",
    "sku_id": 12345,
    "quantity": 1
  }
  ```
- **Response:**
  - `200 OK`: 成功 (または既処理の成功)
  - `400 Bad Request`: バリデーションエラー
  - `409 Conflict`: 
     - **在庫不足** (`INSUFFICIENT_STOCK`)
     - **並行更新競合** (`CONCURRENCY_CONFLICT` - クライアント側でリトライ可)
     - **Operation ID 競合** (`OPERATION_ID_MISMATCH` - 同一IDで異なるパラメータ)
  - `500 Internal Server Error`: サーバー内部エラー

#### 2.2 在庫補償 (Compensate)
減算処理を取り消す（在庫を戻す）。

- **Method:** `POST`
- **URI:** `/v1/inventory/compensate`
- **Request Body:**
  ```json
  {
    "operation_id": "original-operation-uuid", // 減算時のIDを指定想定、あるいは補償操作自体のIDか？
    // 要件定義では「取り消し対象の減算操作を識別できること」とあるが、
    // idempotencyの観点では「補償操作自体のID」も必要になる場合がある。
    // ここではシンプルに、同じ operation_id を指定して「逆操作」を行うSaga的なスタイルを想定するか、
    // あるいは operation_id は新規で、target_operation_id を指定するか。
    // 要件4.1:「入力: sku_id, quantity, operation_id」とあるため、
    // 補償リクエスト自体も operation_id (ユニーク) を持つべきである。
    "operation_id": "compensate-uuid",
    "sku_id": 12345,
    "quantity": 1
  }
  ```
  - **補足:** API設計として、Sagaパターン（Seata）を意識し、「減算を取り消す」意図を示す。
- **Response:**
  - `200 OK`: 成功
  - `400 Bad Request`: 上限超過など

#### 2.3 在庫照会 (Get)
- **Method:** `GET`
- **URI:** `/v1/inventory/{sku_id}`
- **Response Body:**
  ```json
  {
    "sku_id": 12345,
    "quantity": 100, // available
    "last_updated_at": "2026-02-05T..."
  }
  ```
- **Response:**
  - `200 OK`: 成功
  - `404 Not Found`: 指定されたSKUが存在しない

### 3. エラーレスポンス形式
[RFC 7807 (Problem Details for HTTP APIs)](https://tools.ietf.org/html/rfc7807) に準拠、あるいはシンプルなエラー構造を採用する。Rust/Axumのエコシステムに合わせ、以下のような形式を標準とする。

```json
{
  "code": "INSUFFICIENT_STOCK",
  "message": "在庫が不足しています (requested: 5, available: 2)",
  "details": { ... } // オプション
}
```

- **主なエラーコード:**
    - `VALIDATION_ERROR`: 入力値不正
    - `INSUFFICIENT_STOCK`: 在庫不足（ビジネスエラー）
    - `SKU_NOT_FOUND`: 商品未登録
    - `IDEMPOTENCY_CONFLICT`: 異なるリクエスト内容で同一IDが使用された
    - `INTERNAL_ERROR`: 予期せぬエラー

### 4. ロックと整合性
- `POST` リクエストはトランザクション内で **ADR-001** で定めた悲観ロックを行い、厳密な整合性を保証する。
- `GET` リクエストは `READ COMMITTED` 相当（または MVCC によるスナップショット読み取り）でも良いが、可能な限り最新のコミット済みデータを返す。

## 今後の検討課題
- **一括操作API:** 現状は単一SKUのみだが、将来的に `/v1/inventory/batch/decrease` などが必要になる可能性がある。
