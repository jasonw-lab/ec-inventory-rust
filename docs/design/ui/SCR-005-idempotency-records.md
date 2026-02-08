# SCR-005 冪等性レコード

> 画面ID: SCR-005  
> 更新日: 2026-02-08  
> 対応要件: 4.1, 6.3

---

## 1. 画面概要

**目的**: operation_idempotency の調査（トラブルシューティング）

---

## 2. 画面イメージ

```
┌────────────────────────────────────────────────────────────────┐
│ 冪等性レコード調査                                             │
├────────────────────────────────────────────────────────────────┤
│                                                                │
│  検索条件                                                      │
│  ┌──────────────────┐ ┌────────────┐ ┌────────────┐           │
│  │ Operation ID     │ │ ステータス▼│ │ 操作種別▼  │  [検索]  │
│  │ [              ] │ │ □ APPLIED │ │ □ DECREASE │           │
│  └──────────────────┘ │ □ SKIPPED │ │ □ COMPENSATE│          │
│                       │ □ FAILED  │ │ □ INQUIRE  │           │
│                       └────────────┘ └────────────┘           │
│                                                                │
│  ┌──────────────────────────────────────────────────────────┐ │
│  │Operation ID  │操作    │SKU  │数量│ステータス│作成日時   │ │
│  ├──────────────┼────────┼─────┼────┼──────────┼───────────┤ │
│  │ord-abc123    │DECREASE│10001│  2 │APPLIED   │02-04 10:00│ │
│  │ord-abc123    │DECREASE│10001│  2 │SKIPPED   │02-04 10:01│ │
│  │ord-err999    │DECREASE│10002│  5 │FAILED    │02-04 09:50│ │
│  └──────────────────────────────────────────────────────────┘ │
│                                                                │
│  詳細パネル（行選択時）                                        │
│  ┌──────────────────────────────────────────────────────────┐ │
│  │ Operation ID: ord-err999                                  │ │
│  │ エラーメッセージ: Insufficient stock (available: 3, ...  │ │
│  │ 作成日時: 2026-02-04 09:50:00.123456                     │ │
│  └──────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────┘
```

---

## 3. 画面仕様

### 3.1 検索条件

| フィールド | 型 | 説明 | 必須 |
|-----------|------|------|------|
| Operation ID | テキスト | 完全一致または前方一致 | - |
| ステータス | チェックボックス | APPLIED / SKIPPED / FAILED | - |
| 操作種別 | チェックボックス | DECREASE / COMPENSATE / INQUIRE | - |

### 3.2 ステータスの説明

| ステータス | 説明 | 表示色 |
|-----------|------|--------|
| APPLIED | 正常に処理された | 緑 |
| SKIPPED | 重複リクエストでスキップされた | 黄 |
| FAILED | エラーで失敗した | 赤 |

### 3.3 操作種別の説明

| 種別 | 説明 |
|------|------|
| DECREASE | 在庫減算操作 |
| COMPENSATE | 在庫補償操作 |
| INQUIRE | 在庫照会操作 |

### 3.4 一覧項目

| カラム | 説明 | ソート |
|--------|------|--------|
| Operation ID | `operation_idempotency.operation_id` | - |
| 操作 | `operation_idempotency.operation_type` | - |
| SKU | `operation_idempotency.sku_id` | ◯ |
| 数量 | `operation_idempotency.quantity` | - |
| ステータス | `operation_idempotency.status` | - |
| 作成日時 | `operation_idempotency.created_at` | ◯（デフォルト降順） |

### 3.5 詳細パネル

行を選択すると下部に詳細パネルが表示される:

| 項目 | 説明 |
|------|------|
| Operation ID | 完全なID |
| 操作種別 | DECREASE / COMPENSATE / INQUIRE |
| SKU ID | 対象SKU |
| 数量 | リクエストされた数量 |
| ステータス | APPLIED / SKIPPED / FAILED |
| エラーメッセージ | FAILEDの場合のみ表示 |
| 作成日時 | マイクロ秒単位で表示 |

### 3.6 操作

| 操作 | 動作 |
|------|------|
| [検索]ボタン | 検索条件で絞り込み |
| 行クリック | 詳細パネルを表示 |
| SKU IDリンク | 該当SKUのSCR-003へ遷移 |

---

## 4. API呼び出し

| エンドポイント | メソッド | 説明 | タイミング |
|---------------|----------|------|-----------|
| `/admin/idempotency-records` | GET | 冪等性レコード検索 | 画面初期表示、検索実行時 |

### 4.1 リクエストパラメータ

| パラメータ | 型 | 必須 | 説明 |
|-----------|------|------|------|
| `operation_id` | string | - | Operation ID（完全一致または前方一致） |
| `statuses` | string[] | - | `APPLIED`, `SKIPPED`, `FAILED` |
| `operation_types` | string[] | - | `DECREASE`, `COMPENSATE`, `INQUIRE` |
| `page` | integer | - | ページ番号（デフォルト: 1） |
| `per_page` | integer | - | 1ページあたりの件数（デフォルト: 20） |

### 4.2 レスポンス例

```json
{
  "items": [
    {
      "id": 5678,
      "operation_id": "ord-abc123-def456-789012",
      "operation_type": "DECREASE",
      "sku_id": 10001,
      "quantity": 2,
      "status": "APPLIED",
      "error_message": null,
      "created_at": "2026-02-04T10:00:00.123456Z"
    },
    {
      "id": 5679,
      "operation_id": "ord-abc123-def456-789012",
      "operation_type": "DECREASE",
      "sku_id": 10001,
      "quantity": 2,
      "status": "SKIPPED",
      "error_message": null,
      "created_at": "2026-02-04T10:01:00.456789Z"
    },
    {
      "id": 5680,
      "operation_id": "ord-err999-ghi012-345678",
      "operation_type": "DECREASE",
      "sku_id": 10002,
      "quantity": 5,
      "status": "FAILED",
      "error_message": "Insufficient stock (available: 3, requested: 5)",
      "created_at": "2026-02-04T09:50:00.789012Z"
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

## 5. ユースケース

### 5.1 重複リクエストの調査

1. Operation IDで検索
2. 同一Operation IDで複数レコードがある場合、重複リクエストが発生
3. ステータスを確認:
   - 最初のリクエスト: APPLIED
   - 重複リクエスト: SKIPPED

### 5.2 エラーの調査

1. ステータス「FAILED」でフィルタ
2. エラーメッセージを確認
3. 必要に応じてSCR-003で在庫状況を確認

---

## 6. 権限

| ロール | 権限 |
|--------|------|
| 運用管理者 | △ 参照のみ |
| オペレーター | ✗ 非表示 |
| 開発者/SRE | ◯ 全機能 |

---

## 7. 関連画面

- [SCR-003 在庫詳細・調整](./SCR-003-inventory-detail.md) - SKU IDリンクの遷移先
- [SCR-004 変動履歴](./SCR-004-ledger-history.md) - Operation IDからの遷移元

---

## 8. 改訂履歴

| 日付 | バージョン | 変更内容 |
|------|-----------|----------|
| 2026-02-08 | 1.0 | 画面分割により新規作成 |
