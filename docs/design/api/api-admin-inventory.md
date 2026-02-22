# API設計書 - 管理画面API（在庫管理）

> 更新日: 2026-02-22  
> 対象: 管理画面向け在庫管理API  
> 対応画面: SCR-001〜SCR-007

---

## 1. 概要

管理画面（フロントエンド）から呼び出される在庫管理APIの詳細設計。  
ダッシュボード、在庫一覧、在庫詳細・調整、台帳、冪等性レコード、データインポート、システム設定の各画面が使用するエンドポイントを定義する。

**URIプレフィックス:** `/admin`

---

## 2. エンドポイント一覧

| # | メソッド | エンドポイント | 概要 | 対応画面 | 権限 |
|---|---------|--------------|------|---------|------|
| ADM-01 | `GET` | `/admin/dashboard/summary` | ダッシュボードサマリー | SCR-001 | ADMIN/OPERATOR/VIEWER |
| ADM-02 | `GET` | `/admin/dashboard/alerts` | アラート一覧 | SCR-001 | ADMIN/OPERATOR/VIEWER |
| ADM-03 | `GET` | `/admin/inventory` | 在庫一覧 | SCR-002 | ADMIN/OPERATOR/VIEWER |
| ADM-04 | `GET` | `/admin/inventory/{sku_id}` | 在庫詳細 | SCR-003 | ADMIN/OPERATOR/VIEWER |
| ADM-05 | `POST` | `/admin/inventory/{sku_id}/adjustments` | 在庫調整 | SCR-003 | ADMIN/OPERATOR |
| ADM-06 | `GET` | `/admin/inventory/{sku_id}/history` | SKU別変動履歴 | SCR-003 | ADMIN/OPERATOR/VIEWER |
| ADM-07 | `GET` | `/admin/ledger` | 台帳検索 | SCR-004 | ADMIN/OPERATOR/VIEWER |
| ADM-08 | `GET` | `/admin/ledger/export` | 台帳CSV出力 | SCR-004 | ADMIN/OPERATOR |
| ADM-09 | `GET` | `/admin/idempotency-records` | 冪等性レコード検索 | SCR-005 | ADMIN/OPERATOR(参照) |
| ADM-10 | `POST` | `/admin/import/preview` | インポートプレビュー | SCR-006 | ADMIN/OPERATOR |
| ADM-11 | `POST` | `/admin/import/execute` | インポート実行 | SCR-006 | ADMIN/OPERATOR |
| ADM-12 | `GET` | `/admin/settings` | システム設定取得 | SCR-007 | ADMIN |
| ADM-13 | `PUT` | `/admin/settings` | システム設定更新 | SCR-007 | ADMIN |

---

## 3. ADM-01: ダッシュボードサマリー

### 3.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/dashboard/summary` |
| **対応画面** | SCR-001 |
| **権限** | ADMIN, OPERATOR, VIEWER |
| **呼び出しタイミング** | 画面初期表示、自動更新（1分間隔） |

### 3.2 レスポンス — `200 OK`

```json
{
  "total_sku_count": 1234,
  "out_of_stock_count": 12,
  "out_of_stock_change": 3,
  "low_stock_count": 45,
  "low_stock_change": -5,
  "hourly_changes": [
    {
      "hour": "2026-02-22T00:00:00Z",
      "decrease_count": 120,
      "compensate_count": 5
    },
    {
      "hour": "2026-02-22T01:00:00Z",
      "decrease_count": 85,
      "compensate_count": 3
    }
  ],
  "low_stock_threshold": 10
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `total_sku_count` | integer | 総SKU数 |
| `out_of_stock_count` | integer | 在庫切れSKU数 |
| `out_of_stock_change` | integer | 前日比（在庫切れ） |
| `low_stock_count` | integer | 低在庫SKU数 |
| `low_stock_change` | integer | 前日比（低在庫） |
| `hourly_changes` | array | 直近24時間の在庫変動（1時間単位） |
| `hourly_changes[].hour` | string (ISO 8601) | 時間帯 |
| `hourly_changes[].decrease_count` | integer | 減算件数 |
| `hourly_changes[].compensate_count` | integer | 補償件数 |
| `low_stock_threshold` | integer | 現在の低在庫閾値 |

---

## 4. ADM-02: アラート一覧

### 4.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/dashboard/alerts` |
| **対応画面** | SCR-001 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 4.2 レスポンス — `200 OK`

```json
{
  "alerts": [
    {
      "type": "OUT_OF_STOCK",
      "sku_id": 10045,
      "message": "在庫切れ",
      "quantity": 0,
      "occurred_at": "2026-02-22T10:23:00Z"
    },
    {
      "type": "LOW_STOCK",
      "sku_id": 20031,
      "message": "低在庫警告 (残り5個)",
      "quantity": 5,
      "occurred_at": "2026-02-22T10:20:00Z"
    },
    {
      "type": "ERROR_SPIKE",
      "sku_id": 30001,
      "message": "エラー多発 (5分以内に3件)",
      "quantity": null,
      "occurred_at": "2026-02-22T10:15:00Z"
    }
  ]
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `alerts[].type` | string | `OUT_OF_STOCK` / `LOW_STOCK` / `ERROR_SPIKE` |
| `alerts[].sku_id` | integer | 対象SKU ID |
| `alerts[].message` | string | アラートメッセージ |
| `alerts[].quantity` | integer / null | 残在庫数（該当する場合） |
| `alerts[].occurred_at` | string (ISO 8601) | 発生日時 |

---

## 5. ADM-03: 在庫一覧

### 5.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/inventory` |
| **対応画面** | SCR-002 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 5.2 リクエスト — クエリパラメータ

| パラメータ | 型 | 必須 | デフォルト | 説明 |
|-----------|------|:---:|----------|------|
| `sku_id` | integer | - | - | SKU ID（完全一致） |
| `status` | string | - | `all` | `all` / `out_of_stock` / `low_stock` / `normal` |
| `sort_by` | string | - | `sku_id_asc` | `sku_id_asc` / `quantity_asc` / `updated_at_desc` |
| `page` | integer | - | `1` | ページ番号 |
| `per_page` | integer | - | `20` | 1ページあたりの件数 |

### 5.3 レスポンス — `200 OK`

```json
{
  "items": [
    {
      "sku_id": 10001,
      "name": "サンプル商品A",
      "category": "electronics",
      "price": 1500,
      "quantity": 150,
      "status": "normal",
      "created_at": "2026-01-15T09:00:00Z",
      "last_updated_at": "2026-02-22T10:00:00Z"
    },
    {
      "sku_id": 10002,
      "name": "サンプル商品B",
      "category": "books",
      "price": 800,
      "quantity": 5,
      "status": "low_stock",
      "created_at": "2026-01-15T09:00:00Z",
      "last_updated_at": "2026-02-22T09:45:00Z"
    },
    {
      "sku_id": 10003,
      "name": "サンプル商品C",
      "category": "food",
      "price": 300,
      "quantity": 0,
      "status": "out_of_stock",
      "created_at": "2026-01-15T09:00:00Z",
      "last_updated_at": "2026-02-22T08:30:00Z"
    }
  ],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_items": 1234,
    "total_pages": 62
  },
  "low_stock_threshold": 10
}
```

| フィールド | 型 | 説明 |
|-----------|------|------|
| `items[].sku_id` | integer | SKU ID |
| `items[].name` | string | 商品名（productsテーブルから結合） |
| `items[].category` | string | カテゴリ |
| `items[].price` | integer | 単価（税抜） |
| `items[].quantity` | integer | 在庫数 |
| `items[].status` | string | `normal` / `low_stock` / `out_of_stock` |
| `items[].created_at` | string | 作成日時 |
| `items[].last_updated_at` | string | 最終更新日時 |
| `low_stock_threshold` | integer | 低在庫閾値 |

**status判定ロジック:**

| status | 条件 |
|--------|------|
| `out_of_stock` | `quantity = 0` |
| `low_stock` | `0 < quantity < low_stock_threshold` |
| `normal` | `quantity >= low_stock_threshold` |

---

## 6. ADM-04: 在庫詳細

### 6.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/inventory/{sku_id}` |
| **対応画面** | SCR-003 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 6.2 パスパラメータ

| パラメータ | 型 | 説明 |
|-----------|------|------|
| `sku_id` | integer | SKU ID |

### 6.3 レスポンス — `200 OK`

```json
{
  "sku_id": 10001,
  "name": "サンプル商品A",
  "category": "electronics",
  "price": 1500,
  "quantity": 150,
  "created_at": "2026-01-15T09:00:00Z",
  "last_updated_at": "2026-02-22T10:00:00Z"
}
```

### 6.4 エラー — `404 Not Found`

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "指定されたSKUが見つかりません",
    "details": { "sku_id": 99999 }
  }
}
```

---

## 7. ADM-05: 在庫調整

### 7.1 概要

手動での在庫調整を実行する。楽観的ロックにより並行操作の競合を検出する。

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/admin/inventory/{sku_id}/adjustments` |
| **対応画面** | SCR-003 |
| **権限** | ADMIN, OPERATOR |
| **冪等性** | `operation_id` 自動生成（`adj-{UUID}`） |

### 7.2 リクエスト

**パスパラメータ:**

| パラメータ | 型 | 説明 |
|-----------|------|------|
| `sku_id` | integer | SKU ID |

**ボディ:**

```json
{
  "adjustment_type": "increase",
  "quantity": 50,
  "reason": "入荷による補充",
  "last_updated_at": "2026-02-22T10:00:00Z"
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `adjustment_type` | string | ✓ | `increase` / `decrease` |
| `quantity` | integer | ✓ | 正の整数（1〜2,147,483,647） |
| `reason` | string | ✓ | 1〜500文字 |
| `last_updated_at` | string (ISO 8601) | ✓ | 楽観的ロック用（画面読込時の値） |

### 7.3 レスポンス

#### 成功 — `200 OK`

```json
{
  "sku_id": 10001,
  "previous_quantity": 150,
  "new_quantity": 200,
  "operation_id": "adj-550e8400-e29b-41d4-a716-446655440000",
  "adjusted_at": "2026-02-22T11:00:00Z"
}
```

#### エラー — `409 Conflict`（楽観的ロック競合）

```json
{
  "error": {
    "code": "RESOURCE_CONFLICT",
    "message": "在庫が更新されました。再読込してください",
    "details": {
      "current_last_updated_at": "2026-02-22T10:30:00Z"
    }
  }
}
```

#### エラー — `422 Unprocessable Entity`（在庫不足）

```json
{
  "error": {
    "code": "INSUFFICIENT_STOCK",
    "message": "在庫不足: 現在の在庫数は3個です",
    "details": {
      "sku_id": 10001,
      "requested": 5,
      "available": 3
    }
  }
}
```

### 7.4 operation_id の自動生成

```
adj-{UUID v4}
例: adj-550e8400-e29b-41d4-a716-446655440000
```

- プレフィックス `adj-`: 手動調整であることを識別
- `inventory_ledger.operation_type = 'ADJUSTMENT'` として記録

---

## 8. ADM-06: SKU別変動履歴

### 8.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/inventory/{sku_id}/history` |
| **対応画面** | SCR-003 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 8.2 レスポンス — `200 OK`

```json
{
  "history": [
    {
      "created_at": "2026-02-22T10:00:00Z",
      "operation_type": "DECREASE",
      "change_amount": -2,
      "before_quantity": 102,
      "after_quantity": 100,
      "operation_id": "ord-abc123"
    },
    {
      "created_at": "2026-02-22T09:30:00Z",
      "operation_type": "COMPENSATE",
      "change_amount": 3,
      "before_quantity": 99,
      "after_quantity": 102,
      "operation_id": "comp-xyz789",
      "target_operation_id": "ord-def456"
    }
  ],
  "total_count": 156
}
```

- デフォルトで最新10件を返却
- [すべて表示] クリック時はSCR-004（台帳検索）に遷移

---

## 9. ADM-07: 台帳検索

### 9.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/ledger` |
| **対応画面** | SCR-004 |
| **権限** | ADMIN, OPERATOR, VIEWER |

### 9.2 リクエスト — クエリパラメータ

| パラメータ | 型 | 必須 | デフォルト | 説明 |
|-----------|------|:---:|----------|------|
| `sku_id` | integer | - | - | SKU ID（完全一致） |
| `operation_types` | string[] | - | - | `DECREASE`, `COMPENSATE`, `ADJUSTMENT`, `INITIAL_LOAD` |
| `start_datetime` | string (ISO 8601) | - | - | 検索開始日時 |
| `end_datetime` | string (ISO 8601) | - | - | 検索終了日時 |
| `operation_id` | string | - | - | Operation ID（前方一致） |
| `page` | integer | - | `1` | ページ番号 |
| `per_page` | integer | - | `20` | 1ページあたりの件数 |

### 9.3 レスポンス — `200 OK`

```json
{
  "items": [
    {
      "id": 12345,
      "sku_id": 10001,
      "operation_type": "DECREASE",
      "change_amount": -2,
      "before_quantity": 102,
      "after_quantity": 100,
      "operation_id": "ord-abc123-def456-789012",
      "target_operation_id": null,
      "reason": null,
      "created_at": "2026-02-22T10:00:00Z"
    }
  ],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_items": 12345,
    "total_pages": 618
  }
}
```

---

## 10. ADM-08: 台帳CSV出力

### 10.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/ledger/export` |
| **対応画面** | SCR-004 |
| **権限** | ADMIN, OPERATOR |

### 10.2 リクエスト — クエリパラメータ

ADM-07と同様（`page`, `per_page` は不要）

### 10.3 レスポンス

| ヘッダー | 値 |
|---------|-----|
| `Content-Type` | `text/csv; charset=utf-8` |
| `Content-Disposition` | `attachment; filename="inventory_ledger_20260222_100000.csv"` |

**CSV形式:**

```csv
日時,SKU ID,種別,数量,変動前,変動後,Operation ID,理由
2026-02-22T10:00:00Z,10001,DECREASE,-2,102,100,ord-abc123,
2026-02-22T09:30:00Z,10001,COMPENSATE,3,99,102,comp-xyz789,
```

| 項目 | 仕様 |
|------|------|
| 最大件数 | 10,000件 |
| 文字コード | UTF-8（BOM付き） |
| ファイル名 | `inventory_ledger_YYYYMMDD_HHMMSS.csv` |

---

## 11. ADM-09: 冪等性レコード検索

### 11.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/idempotency-records` |
| **対応画面** | SCR-005 |
| **権限** | ADMIN, OPERATOR(参照のみ) |

### 11.2 リクエスト — クエリパラメータ

| パラメータ | 型 | 必須 | デフォルト | 説明 |
|-----------|------|:---:|----------|------|
| `operation_id` | string | - | - | Operation ID（完全一致または前方一致） |
| `statuses` | string[] | - | - | `APPLIED`, `SKIPPED`, `FAILED` |
| `operation_types` | string[] | - | - | `DECREASE`, `COMPENSATE` |
| `page` | integer | - | `1` | ページ番号 |
| `per_page` | integer | - | `20` | 1ページあたりの件数 |

### 11.3 レスポンス — `200 OK`

```json
{
  "items": [
    {
      "operation_id": "ord-abc123-def456-789012",
      "operation_type": "DECREASE",
      "sku_id": 10001,
      "quantity": 2,
      "target_operation_id": null,
      "status": "APPLIED",
      "error_code": null,
      "error_message": null,
      "seen_count": 1,
      "created_at": "2026-02-22T10:00:00.123456Z",
      "last_seen_at": "2026-02-22T10:00:00.123456Z"
    },
    {
      "operation_id": "ord-err999-ghi012-345678",
      "operation_type": "DECREASE",
      "sku_id": 10002,
      "quantity": 5,
      "target_operation_id": null,
      "status": "FAILED",
      "error_code": "INSUFFICIENT_STOCK",
      "error_message": "Insufficient stock (available: 3, requested: 5)",
      "seen_count": 1,
      "created_at": "2026-02-22T09:50:00.789012Z",
      "last_seen_at": "2026-02-22T09:50:00.789012Z"
    }
  ],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_items": 156,
    "total_pages": 8
  }
}
```

---

## 12. ADM-10: インポートプレビュー

### 12.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/admin/import/preview` |
| **対応画面** | SCR-006 |
| **権限** | ADMIN, OPERATOR |
| **Content-Type** | `multipart/form-data` |

### 12.2 リクエスト

| フィールド | 型 | 必須 | 説明 |
|-----------|------|:---:|------|
| `file` | file (CSV) | ✓ | CSVファイル |
| `import_type` | string | ✓ | `new_only` / `overwrite` / `differential` |

### 12.3 レスポンス — `200 OK`

```json
{
  "preview_items": [
    {
      "row_number": 1,
      "sku_id": 10001,
      "csv_quantity": 100,
      "current_quantity": 150,
      "action": "skip",
      "status": "valid",
      "message": "既存SKU"
    },
    {
      "row_number": 2,
      "sku_id": 99999,
      "csv_quantity": 50,
      "current_quantity": null,
      "action": "insert",
      "status": "valid",
      "message": null
    },
    {
      "row_number": 3,
      "sku_id": null,
      "csv_quantity": 20,
      "current_quantity": null,
      "action": "error",
      "status": "invalid",
      "message": "不正なSKU ID: abc"
    }
  ],
  "summary": {
    "total_rows": 3,
    "valid_rows": 1,
    "skip_rows": 1,
    "error_rows": 1
  },
  "warnings": [
    "SKU-10001が重複しています（最後の行を採用）"
  ]
}
```

---

## 13. ADM-11: インポート実行

### 13.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `POST` |
| **URI** | `/admin/import/execute` |
| **対応画面** | SCR-006 |
| **権限** | ADMIN, OPERATOR |
| **Content-Type** | `multipart/form-data` |

### 13.2 リクエスト

ADM-10と同一。

### 13.3 レスポンス — `200 OK`

```json
{
  "result": {
    "processed_count": 1,
    "skipped_count": 1,
    "error_count": 1,
    "errors": [
      {
        "row_number": 3,
        "sku_id": "abc",
        "message": "不正なSKU ID"
      }
    ]
  }
}
```

### 13.4 インポート種別と台帳記録

| インポート種別 | `import_type` | `operation_type` | 動作 |
|-------------|--------------|-----------------|------|
| 新規追加のみ | `new_only` | `INITIAL_LOAD` | 既存SKUはスキップ |
| 上書き | `overwrite` | `ADJUSTMENT` | 既存SKUは在庫数を置換 |
| 差分調整 | `differential` | `ADJUSTMENT` | 既存SKUは差分を加減算 |

---

## 14. ADM-12: システム設定取得

### 14.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `GET` |
| **URI** | `/admin/settings` |
| **対応画面** | SCR-007 |
| **権限** | ADMIN |

### 14.2 レスポンス — `200 OK`

```json
{
  "low_stock_threshold": 10,
  "default_page_size": 20,
  "dashboard_auto_refresh": true,
  "dashboard_refresh_interval_minutes": 1,
  "updated_at": "2026-02-22T10:00:00Z",
  "updated_by": "admin"
}
```

---

## 15. ADM-13: システム設定更新

### 15.1 概要

| 項目 | 値 |
|------|-----|
| **メソッド** | `PUT` |
| **URI** | `/admin/settings` |
| **対応画面** | SCR-007 |
| **権限** | ADMIN |

### 15.2 リクエスト

```json
{
  "low_stock_threshold": 15,
  "default_page_size": 50,
  "dashboard_auto_refresh": true,
  "dashboard_refresh_interval_minutes": 5
}
```

| フィールド | 型 | 必須 | バリデーション |
|-----------|------|:---:|-------------|
| `low_stock_threshold` | integer | ✓ | 1〜10,000 |
| `default_page_size` | integer | ✓ | 10 / 20 / 50 / 100 |
| `dashboard_auto_refresh` | boolean | ✓ | - |
| `dashboard_refresh_interval_minutes` | integer | ✓ | 1〜60 |

### 15.3 レスポンス — `200 OK`

```json
{
  "low_stock_threshold": 15,
  "default_page_size": 50,
  "dashboard_auto_refresh": true,
  "dashboard_refresh_interval_minutes": 5,
  "updated_at": "2026-02-22T11:00:00Z",
  "updated_by": "admin"
}
```

---

## 16. 関連ドキュメント

| ドキュメント | パス |
|-------------|------|
| API共通仕様 | [api-common.md](./api-common.md) |
| API一覧 | [api-index.md](./api-index.md) |
| SCR-001 ダッシュボード | [../ui/SCR-001-dashboard.md](../ui/SCR-001-dashboard.md) |
| SCR-002 在庫一覧 | [../ui/SCR-002-inventory-list.md](../ui/SCR-002-inventory-list.md) |
| SCR-003 在庫詳細・調整 | [../ui/SCR-003-inventory-detail.md](../ui/SCR-003-inventory-detail.md) |
| SCR-004 変動履歴 | [../ui/SCR-004-ledger-history.md](../ui/SCR-004-ledger-history.md) |
| SCR-005 冪等性レコード | [../ui/SCR-005-idempotency-records.md](../ui/SCR-005-idempotency-records.md) |
| SCR-006 データインポート | [../ui/SCR-006-data-import.md](../ui/SCR-006-data-import.md) |
| SCR-007 システム設定 | [../ui/SCR-007-system-settings.md](../ui/SCR-007-system-settings.md) |

---

## 17. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-22 | 1.0 | 初版作成（UI設計書のAPI仕様を集約・詳細化） |
