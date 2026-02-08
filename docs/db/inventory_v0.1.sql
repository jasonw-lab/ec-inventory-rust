-- Inventory Service DB Schema v0.1 (MySQL 8.0+ / InnoDB)
--
-- References:
-- - docs/design/requirements.md
-- - docs/adr/ADR-003-inventory-data-model.md
--
-- Notes:
-- - Phase 1 stores only "available" quantity as `inventory_items.quantity`.
-- - Change APIs must be executed within a transaction using row locks
--   (e.g., `SELECT ... FOR UPDATE`) to prevent overselling.

CREATE DATABASE IF NOT EXISTS ec_inventory
  DEFAULT CHARACTER SET utf8mb4
  DEFAULT COLLATE utf8mb4_0900_ai_ci;

USE ec_inventory;

-- ============================================================
-- 1) Current inventory per SKU
-- ============================================================
CREATE TABLE IF NOT EXISTS inventory_items (
  sku_id BIGINT UNSIGNED NOT NULL,
  quantity INT NOT NULL,
  created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  last_updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
  PRIMARY KEY (sku_id),
  CONSTRAINT chk_inventory_items_quantity_nonnegative CHECK (quantity >= 0)
) ENGINE=InnoDB;

-- ============================================================
-- 1.5) Product Master (Phase 1 Only: Standalone operation)
--      TODO: To be removed/migrated to Product Service in future.
-- ============================================================
CREATE TABLE IF NOT EXISTS products (
  sku_id BIGINT UNSIGNED NOT NULL,
  name VARCHAR(255) NOT NULL,
  category VARCHAR(64) NOT NULL,
  price INT UNSIGNED NOT NULL DEFAULT 0 COMMENT '単価（税抜）',
  created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  updated_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
  PRIMARY KEY (sku_id)
) ENGINE=InnoDB;

-- ============================================================
-- 2) Idempotency records (deduplication)
-- ============================================================
CREATE TABLE IF NOT EXISTS operation_idempotency (
  operation_id VARCHAR(128) NOT NULL,
  sku_id BIGINT UNSIGNED NOT NULL,
  operation_type ENUM('DECREASE','COMPENSATE','INITIAL_LOAD','ADJUSTMENT') NOT NULL,
  quantity INT NOT NULL,
  target_operation_id VARCHAR(128) NULL,
  status ENUM('APPLIED','FAILED','SKIPPED') NOT NULL,
  error_code VARCHAR(64) NULL,
  error_message VARCHAR(255) NULL,
  seen_count BIGINT UNSIGNED NOT NULL DEFAULT 1,
  created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  last_seen_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  PRIMARY KEY (operation_id),
  KEY idx_operation_idempotency_created_at (created_at),
  KEY idx_operation_idempotency_sku_created_at (sku_id, created_at),
  KEY idx_operation_idempotency_target_operation_id (target_operation_id),
  CONSTRAINT chk_operation_idempotency_operation_id_format CHECK (operation_id REGEXP '^[A-Za-z0-9-]{1,128}$'),
  CONSTRAINT chk_operation_idempotency_target_operation_id_format CHECK (target_operation_id IS NULL OR target_operation_id REGEXP '^[A-Za-z0-9-]{1,128}$'),
  CONSTRAINT chk_operation_idempotency_quantity_positive CHECK (quantity > 0)
) ENGINE=InnoDB;

-- ============================================================
-- 3) Inventory ledger (audit trail for applied changes)
-- ============================================================
CREATE TABLE IF NOT EXISTS inventory_ledger (
  id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  operation_id VARCHAR(128) NOT NULL,
  target_operation_id VARCHAR(128) NULL,
  sku_id BIGINT UNSIGNED NOT NULL,
  operation_type ENUM('DECREASE','COMPENSATE','INITIAL_LOAD','ADJUSTMENT') NOT NULL,
  change_amount INT NOT NULL,
  before_quantity INT NOT NULL,
  after_quantity INT NOT NULL,
  reason VARCHAR(255) NULL,
  created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  PRIMARY KEY (id),
  KEY idx_inventory_ledger_operation_id (operation_id),
  KEY idx_inventory_ledger_target_operation_id (target_operation_id),
  KEY idx_inventory_ledger_sku_created_at (sku_id, created_at),
  CONSTRAINT chk_inventory_ledger_operation_id_format CHECK (operation_id REGEXP '^[A-Za-z0-9-]{1,128}$'),
  CONSTRAINT chk_inventory_ledger_target_operation_id_format CHECK (target_operation_id IS NULL OR target_operation_id REGEXP '^[A-Za-z0-9-]{1,128}$')
) ENGINE=InnoDB;
