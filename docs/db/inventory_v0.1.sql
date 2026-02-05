-- 在庫管理マイクロサービス DBスキーマ (MySQL 8.0+)
-- 要件: 在庫減算/補償、Saga(XID)対応、冪等性テーブル

-- 推奨: 専用DBユーザー作成・権限付与は環境側で実施

CREATE DATABASE IF NOT EXISTS ec_inventory
	DEFAULT CHARACTER SET utf8mb4
	DEFAULT COLLATE utf8mb4_0900_ai_ci;

USE ec_inventory;

-- 在庫の現在値（SKU単位）
-- 減算/補償は必ずトランザクション内で
--   SELECT ... FOR UPDATE
-- してから更新する。
CREATE TABLE IF NOT EXISTS inventory_stocks (
	sku_id        BIGINT UNSIGNED NOT NULL,
	available_qty INT NOT NULL,
	created_at    TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
	updated_at    TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
	PRIMARY KEY (sku_id),
	CONSTRAINT chk_inventory_stocks_available_qty_nonnegative CHECK (available_qty >= 0)
) ENGINE=InnoDB;

-- 冪等性レコード
-- 同一XIDでのリトライ（同一エンドポイント/同一SKU）を検知して二重更新を防ぐ。
-- operation はエンドポイントを表す。
CREATE TABLE IF NOT EXISTS idempotency_records (
	id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
	xid           VARCHAR(128) NOT NULL,
	operation     ENUM('DECREASE','COMPENSATE','INQUIRE') NOT NULL,
	sku_id        BIGINT UNSIGNED NOT NULL,
	quantity      INT NOT NULL,
	status        ENUM('APPLIED','SKIPPED','FAILED') NOT NULL,
	error_message VARCHAR(512) NULL,
	created_at    TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
	PRIMARY KEY (id),
	UNIQUE KEY uq_idem_xid_op_sku (xid, operation, sku_id),
	KEY idx_idem_xid_created (xid, created_at),
	KEY idx_idem_sku_created (sku_id, created_at)
) ENGINE=InnoDB;

-- 監査/追跡用の台帳（任意だが、調査・再現・分析に有用）
-- delta_qty: 減算は負、補償は正
CREATE TABLE IF NOT EXISTS inventory_ledger (
	id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
	xid        VARCHAR(128) NOT NULL,
	sku_id     BIGINT UNSIGNED NOT NULL,
	reason     ENUM('DECREASE','COMPENSATE') NOT NULL,
	delta_qty  INT NOT NULL,
	created_at TIMESTAMP(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
	PRIMARY KEY (id),
	UNIQUE KEY uq_ledger_xid_reason_sku (xid, reason, sku_id),
	KEY idx_ledger_sku_created (sku_id, created_at)
) ENGINE=InnoDB;

