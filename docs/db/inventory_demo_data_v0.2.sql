-- Inventory Service Demo Data v0.2 (MySQL 8.0+)
--
-- Goal:
-- - Provide "plenty" of demo data for daily demos across ~3 months
--   (2026-02-01 .. 2026-04-30), including idempotency and ledger rows.
-- - Provide auth demo users (admin, operator, viewer, demo) per ADR-009.
--
-- Prerequisites:
-- - Run schema first: docs/db/inventory_v0.2.sql
-- - DB 'ec_inventory' must already exist.
--   * If you ran 'DROP DATABASE ec_inventory', re-apply the schema DDL first:
--       mysql -h 127.0.0.1 -u root -p < docs/db/inventory_v0.2.sql
--   * Then run this file:
--       mysql -h 127.0.0.1 -u root -p < docs/db/inventory_demo_data_v0.2.sql
-- - This file uses TRUNCATE (not DROP): テーブルクリア後の再投入を想定。
--   'DROP DATABASE' を実行した場合は必ずスキーマDDLを先に再適用すること。
--
-- Notes:
-- - Operations are inserted with status APPLIED, FAILED, or SKIPPED.
-- - Only APPLIED operations affect the inventory ledger.
-- - Inventory current quantities are updated to match the APPLIED ledger operations.
-- - Password for demo users: admin="admin123", others="demo1234" (Argon2id hash below).
--
-- To recreate demo users via API after startup:
--       POST /v1/admin/users  with username/password/role
--   (B) Replace the DEMO_SALT_* and DEMO_HASH_* placeholders with real
--       Argon2id hashes generated via a seed script:
--         cargo run --bin seed_demo_users  (see docs/impl/impl-guide.md)
--
USE ec_inventory;

SET SESSION cte_max_recursion_depth = 10000;

-- Idempotent reset: clear tables then re-insert demo data
SET FOREIGN_KEY_CHECKS = 0;
TRUNCATE TABLE refresh_tokens;
TRUNCATE TABLE users;
TRUNCATE TABLE inventory_ledger;
TRUNCATE TABLE operation_idempotency;
TRUNCATE TABLE products;
TRUNCATE TABLE inventory_items;
SET FOREIGN_KEY_CHECKS = 1;

-- ------------------------------------------------------------
-- 1) Seed inventory master (SKU master is another service)
-- ------------------------------------------------------------
-- 1-1) "Hot" SKUs used for daily change history (10001..10030)
INSERT INTO inventory_items (sku_id, quantity, created_at, last_updated_at)
WITH RECURSIVE hot_skus AS (
  SELECT 10001 AS sku_id
  UNION ALL
  SELECT sku_id + 1 FROM hot_skus WHERE sku_id < 10030
)
SELECT
  sku_id,
  500 AS quantity,
  '2026-02-01 00:00:00.000000' AS created_at,
  '2026-02-01 00:00:00.000000' AS last_updated_at
FROM hot_skus;

-- 1-2) Additional SKUs to make inventory list look realistic (20000..20499)
INSERT INTO inventory_items (sku_id, quantity, created_at, last_updated_at)
WITH RECURSIVE seq AS (
  SELECT 0 AS n
  UNION ALL
  SELECT n + 1 FROM seq WHERE n < 499
)
SELECT
  20000 + n AS sku_id,
  CASE
    WHEN MOD(n, 37) = 0 THEN 0         -- sold out
    WHEN MOD(n, 11) = 0 THEN 5         -- low stock
    ELSE 50 + MOD(n * 17, 450)         -- normal
  END AS quantity,
  '2026-02-01 00:00:00.000000' AS created_at,
  '2026-02-01 00:00:00.000000' AS last_updated_at
FROM seq;

-- 1-3) Populate Products (Phase 1)
INSERT INTO products (sku_id, name, category, price, created_at, updated_at)
WITH RECURSIVE hot_skus AS (
  SELECT 10001 AS sku_id
  UNION ALL
  SELECT sku_id + 1 FROM hot_skus WHERE sku_id < 10030
),
seq AS (
  SELECT 0 AS n
  UNION ALL
  SELECT n + 1 FROM seq WHERE n < 499
),
all_skus AS (
  SELECT sku_id FROM hot_skus
  UNION ALL
  SELECT 20000 + n AS sku_id FROM seq
)
SELECT
  sku_id,
  CASE
    WHEN sku_id BETWEEN 10001 AND 10030 THEN CONCAT('Hot Item ', sku_id)
    ELSE CONCAT('Standard Item ', sku_id)
  END AS name,
  CASE
    WHEN MOD(sku_id, 4) = 0 THEN 'Electronics'
    WHEN MOD(sku_id, 4) = 1 THEN 'Books'
    WHEN MOD(sku_id, 4) = 2 THEN 'Home'
    ELSE 'Outdoor'
  END AS category,
  CASE
    WHEN MOD(sku_id, 4) = 0 THEN 50000 + MOD(sku_id * 7, 150000)  -- Electronics: 50,000-200,000
    WHEN MOD(sku_id, 4) = 1 THEN 500 + MOD(sku_id * 3, 4500)      -- Books: 500-5,000
    WHEN MOD(sku_id, 4) = 2 THEN 1000 + MOD(sku_id * 5, 29000)    -- Home: 1,000-30,000
    ELSE 3000 + MOD(sku_id * 11, 47000)                           -- Outdoor: 3,000-50,000
  END AS price,
  '2026-02-01 00:00:00.000000' AS created_at,
  '2026-02-01 00:00:00.000000' AS updated_at
FROM all_skus;

-- ------------------------------------------------------------
-- 2) Generate ~3 months of daily operations for hot SKUs
-- ------------------------------------------------------------
DROP TEMPORARY TABLE IF EXISTS tmp_events;
CREATE TEMPORARY TABLE tmp_events (
  operation_id VARCHAR(128) NOT NULL,
  target_operation_id VARCHAR(128) NULL,
  sku_id BIGINT UNSIGNED NOT NULL,
  operation_type ENUM('DECREASE','COMPENSATE','INITIAL_LOAD','ADJUSTMENT') NOT NULL,
  change_amount INT NOT NULL,
  reason VARCHAR(255) NULL,
  created_at DATETIME(6) NOT NULL,
  PRIMARY KEY (operation_id),
  KEY idx_tmp_events_sku_created (sku_id, created_at),
  KEY idx_tmp_events_target_operation_id (target_operation_id)
) ENGINE=InnoDB;

INSERT INTO tmp_events (operation_id, target_operation_id, sku_id, operation_type, change_amount, reason, created_at)
WITH RECURSIVE
dates AS (
  SELECT DATE('2026-02-01') AS d
  UNION ALL
  SELECT d + INTERVAL 1 DAY FROM dates WHERE d < DATE('2026-04-30')
),
hot_skus AS (
  SELECT 10001 AS sku_id
  UNION ALL
  SELECT sku_id + 1 FROM hot_skus WHERE sku_id < 10030
),
seq2 AS (
  SELECT 1 AS seq
  UNION ALL
  SELECT 2 AS seq
),
decreases AS (
  SELECT
    CONCAT('ord-', DATE_FORMAT(d, '%Y%m%d'), '-', sku_id, '-', seq) AS operation_id,
    NULL AS target_operation_id,
    sku_id,
    'DECREASE' AS operation_type,
    -(
      1 + MOD(CRC32(CONCAT(DATE_FORMAT(d, '%Y%m%d'), '-', sku_id, '-', seq)), 3)
    ) AS change_amount,
    NULL AS reason,
    TIMESTAMP(d, '10:00:00') + INTERVAL (sku_id - 10001) MINUTE + INTERVAL (seq - 1) * 10 MINUTE AS created_at
  FROM dates
  CROSS JOIN hot_skus
  CROSS JOIN seq2
  WHERE seq = 1 OR (seq = 2 AND MOD(TO_DAYS(d), 5) = 0) -- add some extra traffic periodically
),
compensates AS (
  SELECT
    CONCAT('cmp-', DATE_FORMAT(d, '%Y%m%d'), '-', sku_id, '-1') AS operation_id,
    CONCAT('ord-', DATE_FORMAT(d, '%Y%m%d'), '-', sku_id, '-1') AS target_operation_id,
    sku_id,
    'COMPENSATE' AS operation_type,
    1 AS change_amount,
    NULL AS reason,
    TIMESTAMP(d, '15:00:00') + INTERVAL (sku_id - 10001) MINUTE AS created_at
  FROM dates
  CROSS JOIN hot_skus
  WHERE MOD(TO_DAYS(d), 7) = 0 -- weekly-ish compensate samples
),
monthly_adjustments AS (
  SELECT
    CONCAT('adj-', DATE_FORMAT(d, '%Y%m%d'), '-', sku_id, '-1') AS operation_id,
    NULL AS target_operation_id,
    sku_id,
    'ADJUSTMENT' AS operation_type,
    CASE
      WHEN MONTH(d) = 2 THEN 20
      WHEN MONTH(d) = 3 THEN -10
      ELSE 30
    END AS change_amount,
    '棚卸/入荷の一括調整（デモ）' AS reason,
    TIMESTAMP(d, '18:30:00') + INTERVAL (sku_id - 10001) MINUTE AS created_at
  FROM dates
  CROSS JOIN (
    SELECT 10001 AS sku_id UNION ALL SELECT 10002 UNION ALL SELECT 10003 UNION ALL SELECT 10004 UNION ALL SELECT 10005
  ) t
  WHERE DAY(d) = 1 -- 1st day of each month
)
SELECT * FROM decreases
UNION ALL
SELECT * FROM compensates
UNION ALL
SELECT * FROM monthly_adjustments;

-- ------------------------------------------------------------
-- 3) Materialize ledger rows with consistent before/after qty
-- ------------------------------------------------------------
DROP TEMPORARY TABLE IF EXISTS tmp_ledger_rows;
CREATE TEMPORARY TABLE tmp_ledger_rows
WITH event_with_base AS (
  SELECT
    e.operation_id,
    e.target_operation_id,
    e.sku_id,
    e.operation_type,
    e.change_amount,
    e.reason,
    e.created_at,
    i.quantity AS base_quantity
  FROM tmp_events e
  JOIN inventory_items i ON i.sku_id = e.sku_id
),
event_with_running AS (
  SELECT
    operation_id,
    target_operation_id,
    sku_id,
    operation_type,
    change_amount,
    reason,
    created_at,
    base_quantity,
    SUM(change_amount) OVER (PARTITION BY sku_id ORDER BY created_at, operation_id) AS cum_change
  FROM event_with_base
)
SELECT
  operation_id,
  target_operation_id,
  sku_id,
  operation_type,
  change_amount,
  (base_quantity + cum_change - change_amount) AS before_quantity,
  (base_quantity + cum_change) AS after_quantity,
  reason,
  created_at
FROM event_with_running;

-- 3-1) Insert ledger
INSERT INTO inventory_ledger (
  operation_id,
  target_operation_id,
  sku_id,
  operation_type,
  change_amount,
  before_quantity,
  after_quantity,
  reason,
  created_at
)
SELECT
  operation_id,
  target_operation_id,
  sku_id,
  operation_type,
  change_amount,
  before_quantity,
  after_quantity,
  reason,
  created_at
FROM tmp_ledger_rows
WHERE NOT (
  -- Exclude SKIPPED records (every 5th day, sku_id MOD 3 = 0)
  (MOD(DAYOFYEAR(created_at), 5) = 0 AND MOD(sku_id, 3) = 0)
  OR
  -- Exclude FAILED records (every 7th day, sku_id MOD 5 = 0)
  (MOD(DAYOFYEAR(created_at), 7) = 0 AND MOD(sku_id, 5) = 0)
)
ORDER BY created_at, operation_id;

-- 3-2) Insert idempotency records
INSERT INTO operation_idempotency (
  operation_id,
  sku_id,
  operation_type,
  quantity,
  target_operation_id,
  status,
  error_code,
  error_message,
  seen_count,
  created_at,
  last_seen_at
)
SELECT
  operation_id,
  sku_id,
  operation_type,
  ABS(change_amount) AS quantity,
  target_operation_id,
  CASE
    -- Every 5th day, make some SKIPPED records (about 20% of daily operations)
    WHEN MOD(DAYOFYEAR(created_at), 5) = 0 AND MOD(sku_id, 3) = 0 THEN 'SKIPPED'
    -- Every 7th day, make some FAILED records (about 14% of daily operations)
    WHEN MOD(DAYOFYEAR(created_at), 7) = 0 AND MOD(sku_id, 5) = 0 THEN 'FAILED'
    -- Rest are APPLIED
    ELSE 'APPLIED'
  END AS status,
  CASE
    WHEN MOD(DAYOFYEAR(created_at), 7) = 0 AND MOD(sku_id, 5) = 0 THEN 'INSUFFICIENT_STOCK'
    ELSE NULL
  END AS error_code,
  CASE
    WHEN MOD(DAYOFYEAR(created_at), 7) = 0 AND MOD(sku_id, 5) = 0 THEN '在庫不足のため処理失敗'
    ELSE NULL
  END AS error_message,
  1 AS seen_count,
  created_at,
  created_at AS last_seen_at
FROM tmp_events;

-- 3-3) Update current inventory quantities to match ledger end state
UPDATE inventory_items ii
JOIN (
  SELECT sku_id, after_quantity AS final_quantity, created_at AS last_at
  FROM (
    SELECT
      sku_id,
      after_quantity,
      created_at,
      operation_id,
      ROW_NUMBER() OVER (PARTITION BY sku_id ORDER BY created_at DESC, operation_id DESC) AS rn
    FROM tmp_ledger_rows
    WHERE NOT (
      -- Exclude SKIPPED records
      (MOD(DAYOFYEAR(created_at), 5) = 0 AND MOD(sku_id, 3) = 0)
      OR
      -- Exclude FAILED records
      (MOD(DAYOFYEAR(created_at), 7) = 0 AND MOD(sku_id, 5) = 0)
    )
  ) t
  WHERE rn = 1
) last_by_sku ON last_by_sku.sku_id = ii.sku_id
SET
  ii.quantity = last_by_sku.final_quantity,
  ii.last_updated_at = last_by_sku.last_at;

DROP TEMPORARY TABLE IF EXISTS tmp_ledger_rows;
DROP TEMPORARY TABLE IF EXISTS tmp_events;

-- ============================================================
-- 4) Demo users (ADR-009 §1.3)
--    Password for all demo users: "demo1234"
--    Hash generated with Argon2id (memory=19456KB, iterations=2, parallelism=1)
-- ============================================================
--
INSERT INTO users (id, username, password_hash, role, is_active, created_at, updated_at, last_login_at)
VALUES
  -- admin user (password: admin123)
  (
    '550e8400-e29b-41d4-a716-446655440001',
    'admin',
    '$argon2id$v=19$m=19456,t=2,p=1$ct2LOadUeJDe7QfEJz9TqQ$4IAb8/kQT07C0sxuVNwBxHOu8Q2PFCZulRnmgge60NI',
    'ADMIN',
    TRUE,
    '2026-02-01 00:00:00.000000',
    '2026-02-21 10:00:00.000000',
    '2026-02-21 10:00:00.000000'
  ),
  -- demo user (password: demo1234) — shows 在庫管理 and システム管理 only
  (
    '550e8400-e29b-41d4-a716-446655440005',
    'demo',
    '$argon2id$v=19$m=19456,t=2,p=1$5i/fMXF68T6lJyJrfznZKQ$qDLDKuaaNf+CpRRyXZjRdDTLppVi7DS5FiZCcpp5OHU',
    'ADMIN',
    TRUE,
    '2026-02-01 00:00:00.000000',
    '2026-02-21 10:00:00.000000',
    '2026-02-21 10:00:00.000000'
  ),
  -- operator user (password: demo1234)
  (
    '550e8400-e29b-41d4-a716-446655440002',
    'operator',
    '$argon2id$v=19$m=19456,t=2,p=1$JL4E7ekxurj4tptn6rZ9pQ$9CQo2/jHZovPMG3/ROMJN8Ln8OvpZKystCSDxBVMqwg',
    'OPERATOR',
    TRUE,
    '2026-02-01 00:00:00.000000',
    '2026-02-15 14:30:00.000000',
    '2026-02-15 14:30:00.000000'
  ),
  -- viewer user (password: demo1234)
  (
    '550e8400-e29b-41d4-a716-446655440003',
    'viewer',
    '$argon2id$v=19$m=19456,t=2,p=1$sMInsqPlp+b4aVdrEIKy5Q$HowNU6JG5KcE20bfSapCSkfw2ji3SlA4c4uyOtCiKvo',
    'VIEWER',
    TRUE,
    '2026-02-01 00:00:00.000000',
    '2026-02-10 09:15:00.000000',
    '2026-02-10 09:15:00.000000'
  ),
  -- inactive user (password: demo1234, for testing deactivation)
  (
    '550e8400-e29b-41d4-a716-446655440004',
    'inactive_user',
    '$argon2id$v=19$m=19456,t=2,p=1$usN4x5qWN1XYTyrVqwCFbA$wBD0WxxChfNxtAxTMLRkf/tVSwaCxb6v1tc5NnLM0ZI',
    'OPERATOR',
    FALSE,
    '2026-02-01 00:00:00.000000',
    '2026-02-05 11:00:00.000000',
    '2026-02-05 11:00:00.000000'
  );

-- ============================================================
-- 5) Demo refresh tokens (ADR-009 §1.3)
--    Simulates active and revoked sessions
-- ============================================================
INSERT INTO refresh_tokens (user_id, token_hash, expires_at, revoked, created_at)
VALUES
  -- admin: active session
  (
    '550e8400-e29b-41d4-a716-446655440001',
    'sha256_demo_refresh_token_admin_active_001',
    '2026-02-28 10:00:00.000000',
    FALSE,
    '2026-02-21 10:00:00.000000'
  ),
  -- admin: revoked session (previous login)
  (
    '550e8400-e29b-41d4-a716-446655440001',
    'sha256_demo_refresh_token_admin_revoked_001',
    '2026-02-14 10:00:00.000000',
    TRUE,
    '2026-02-07 10:00:00.000000'
  ),
  -- operator: active session
  (
    '550e8400-e29b-41d4-a716-446655440002',
    'sha256_demo_refresh_token_operator_active_001',
    '2026-02-22 14:30:00.000000',
    FALSE,
    '2026-02-15 14:30:00.000000'
  ),
  -- viewer: active session
  (
    '550e8400-e29b-41d4-a716-446655440003',
    'sha256_demo_refresh_token_viewer_active_001',
    '2026-02-17 09:15:00.000000',
    FALSE,
    '2026-02-10 09:15:00.000000'
  ),
  -- viewer: expired token (not revoked, but past expires_at)
  (
    '550e8400-e29b-41d4-a716-446655440003',
    'sha256_demo_refresh_token_viewer_expired_001',
    '2026-02-08 09:15:00.000000',
    FALSE,
    '2026-02-01 09:15:00.000000'
  );
