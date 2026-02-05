# DB設計（在庫管理）

## 目的
- 在庫減算/補償を安全に実行（行ロック前提）
- Saga のXIDによる冪等性を保証（リトライで二重更新しない）

## テーブル

### `inventory_stocks`
SKUごとの現在の在庫数。
- PK: `sku_id`
- `available_qty`: 現在の有効在庫（0以上）

運用上の前提:
- 減算/補償は必ずトランザクション内で `SELECT ... FOR UPDATE` してから更新する

### `idempotency_records`
同一XIDの重複リクエスト検知。
- ユニーク: `(xid, operation, sku_id)`
- `operation`: `DECREASE` / `COMPENSATE` / `INQUIRE`
- `status`: `APPLIED`（処理した）/ `SKIPPED`（重複なのでスキップ）/ `FAILED`

### `inventory_ledger`
監査/追跡用の台帳（「いつ/どのXIDが/どのSKUを/いくつ動かしたか」）。
- ユニーク: `(xid, reason, sku_id)`
- `delta_qty`: 減算は負、補償は正

## 典型的なトランザクション（実装ガイド）

### 在庫減算（DECREASE）
1. `idempotency_records` を `(xid,'DECREASE',sku_id)` で参照（存在すれば成功扱いで返す）
2. `inventory_stocks` を `SELECT ... FOR UPDATE`
3. `available_qty >= quantity` を満たすことを確認
4. `available_qty = available_qty - quantity` に更新
5. `idempotency_records` と `inventory_ledger` をINSERT

### 在庫補償（COMPENSATE）
1. `(xid,'COMPENSATE',sku_id)` を参照（存在すれば成功扱いで返す）
2. `inventory_stocks` を `SELECT ... FOR UPDATE`
3. `available_qty = available_qty + quantity` に更新
4. `idempotency_records` と `inventory_ledger` をINSERT

補足:
- 「減算が未実施なのに補償が来た」ケースを厳密に防ぎたい場合は、`DECREASE` 側の実施記録を必須にする（例: 補償時に `(xid,'DECREASE',sku_id)` の存在チェック）
