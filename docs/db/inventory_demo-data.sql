-- デモデータ (MySQL 8.0+)
USE ec_inventory;

-- 何度でも流せるように初期化
DELETE FROM inventory_ledger;
DELETE FROM idempotency_records;
DELETE FROM inventory_stocks;

INSERT INTO inventory_stocks (sku_id, available_qty)
VALUES
	(1001001, 120),
	(1001002, 0),
	(1001003, 8),
	(2002001, 999);

