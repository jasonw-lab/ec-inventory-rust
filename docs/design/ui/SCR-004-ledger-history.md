# SCR-004 変動履歴（台帳）

> 画面ID: SCR-004  
> 更新日: 2026-02-08  
> 対応要件: 6.3

---

## 1. 画面概要

**目的**: inventory_ledgerの検索・監査

---

## 2. 画面イメージ

```
┌────────────────────────────────────────────────────────────────┐
│ 在庫変動履歴                                       [CSV出力]  │
├────────────────────────────────────────────────────────────────┤
│                                                                │
│  検索条件                                                      │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌────────────┐  │
│  │ SKU ID     │ │ 操作種別▼  │ │ 開始日時   │ │ 終了日時   │  │
│  │ [        ] │ │ □ 減算    │ │ [        ] │ │ [        ] │  │
│  └────────────┘ │ □ 補償    │ └────────────┘ └────────────┘  │
│                 └────────────┘                                 │
│  ┌────────────────┐                                            │
│  │ Operation ID   │                               [検索]       │
│  │ [            ] │                                            │
│  └────────────────┘                                            │
│                                                                │
│  ┌──────────────────────────────────────────────────────────┐ │
│  │ 日時             │SKU ID │種別 │数量 │Operation ID       │ │
│  ├──────────────────┼───────┼─────┼─────┼───────────────────┤ │
│  │2026-02-04 10:00  │ 10001 │減算 │  -2 │ord-abc123-...     │ │
│  │2026-02-04 09:58  │ 10002 │減算 │  -1 │ord-def456-...     │ │
│  │2026-02-04 09:45  │ 10001 │補償 │  +3 │ord-xyz789-...     │ │
│  │2026-02-04 09:30  │ 10003 │減算 │  -5 │ord-ghi012-...     │ │
│  └──────────────────────────────────────────────────────────┘ │
│                                                                │
│  << < 1 2 3 ... 100 > >>        表示: 20件/全12,345件         │
└────────────────────────────────────────────────────────────────┘
```

---

## 3. 画面仕様

### 3.1 検索条件

| フィールド | 型 | 説明 | 必須 |
|-----------|------|------|------|
| SKU ID | テキスト | **完全一致検索**（数値型のため） | - |
| 操作種別 | チェックボックス | DECREASE / COMPENSATE / ADJUSTMENT / INITIAL_LOAD | - |
| 開始日時 | 日時ピッカー | 検索範囲の開始 | - |
| 終了日時 | 日時ピッカー | 検索範囲の終了 | - |
| Operation ID | テキスト | 前方一致検索 | - |

### 3.2 操作種別の説明

| 種別 | 説明 | 表示ラベル |
|------|------|----------|
| DECREASE | 在庫減算（注文確定時） | 減算 |
| COMPENSATE | 在庫補償（キャンセル時） | 補償 |
| ADJUSTMENT | 手動調整 | 調整 |
| INITIAL_LOAD | 初期データ投入 | 初期投入 |

### 3.3 一覧項目

| カラム | 説明 | ソート |
|--------|------|--------|
| 日時 | `inventory_ledger.created_at` | ◯（デフォルト降順） |
| SKU ID | `inventory_ledger.sku_id`（リンク） | ◯ |
| 種別 | `inventory_ledger.operation_type` | - |
| 数量 | `inventory_ledger.quantity_change` | - |
| Operation ID | `inventory_ledger.operation_id`（リンク） | - |

### 3.4 ページネーション

- デフォルト表示件数: 20件
- 選択肢: 10 / 20 / 50 / 100件
- 最大取得可能件数: 10,000件

### 3.5 操作

| 操作 | 動作 |
|------|------|
| [検索]ボタン | 検索条件で絞り込み |
| [CSV出力]ボタン | 検索結果をCSVでダウンロード |
| SKU IDリンク | 該当SKUのSCR-003へ遷移 |
| Operation IDリンク | 該当IDでSCR-005へ遷移 |

### 3.6 CSV出力仕様

| 項目 | 仕様 |
|------|------|
| ファイル名 | `inventory_ledger_YYYYMMDD_HHMMSS.csv` |
| 最大件数 | 10,000件 |
| 文字コード | UTF-8（BOM付き） |
| 項目 | 日時, SKU ID, 種別, 数量, Operation ID |

---

## 4. API呼び出し

| エンドポイント | メソッド | 説明 | タイミング |
|---------------|----------|------|-----------|
| `/admin/ledger` | GET | 台帳検索 | 画面初期表示、検索実行時 |
| `/admin/ledger/export` | GET | CSV出力 | CSV出力ボタン押下時 |

### 4.1 `/admin/ledger` リクエストパラメータ

| パラメータ | 型 | 必須 | 説明 |
|-----------|------|------|------|
| `sku_id` | integer | - | SKU ID（完全一致） |
| `operation_types` | string[] | - | `DECREASE`, `COMPENSATE`, `ADJUSTMENT`, `INITIAL_LOAD` |
| `start_datetime` | datetime | - | 検索開始日時（ISO 8601） |
| `end_datetime` | datetime | - | 検索終了日時（ISO 8601） |
| `operation_id` | string | - | Operation ID（前方一致） |
| `page` | integer | - | ページ番号（デフォルト: 1） |
| `per_page` | integer | - | 1ページあたりの件数（デフォルト: 20） |

### 4.2 `/admin/ledger` レスポンス例

```json
{
  "items": [
    {
      "id": 12345,
      "sku_id": 10001,
      "operation_type": "DECREASE",
      "quantity_change": -2,
      "operation_id": "ord-abc123-def456-789012",
      "created_at": "2026-02-04T10:00:00Z"
    },
    {
      "id": 12344,
      "sku_id": 10002,
      "operation_type": "DECREASE",
      "quantity_change": -1,
      "operation_id": "ord-def456-ghi789-012345",
      "created_at": "2026-02-04T09:58:00Z"
    },
    {
      "id": 12343,
      "sku_id": 10001,
      "operation_type": "COMPENSATE",
      "quantity_change": 3,
      "operation_id": "ord-xyz789-abc012-345678",
      "created_at": "2026-02-04T09:45:00Z"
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

### 4.3 `/admin/ledger/export` リクエストパラメータ

検索条件は `/admin/ledger` と同様（`page`, `per_page` は不要）

### 4.4 `/admin/ledger/export` レスポンス

- Content-Type: `text/csv; charset=utf-8`
- Content-Disposition: `attachment; filename="inventory_ledger_20260204_100000.csv"`

---

## 5. 権限

| ロール | 権限 |
|--------|------|
| 運用管理者 | ◯ 全機能 |
| オペレーター | ◯ 参照のみ |
| 開発者/SRE | ◯ 全機能 |

---

## 6. 関連画面

- [SCR-002 在庫一覧](./SCR-002-inventory-list.md) - 前画面
- [SCR-003 在庫詳細・調整](./SCR-003-inventory-detail.md) - SKU IDリンクの遷移先
- [SCR-005 冪等性レコード](./SCR-005-idempotency-records.md) - Operation IDリンクの遷移先

---

## 7. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-08 | 1.0 | 画面分割により新規作成 |
