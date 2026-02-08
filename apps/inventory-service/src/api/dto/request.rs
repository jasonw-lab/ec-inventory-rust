//! API request DTOs.

use serde::Deserialize;
use validator::Validate;

/// Request body for POST /v1/inventory/decrease
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct DecreaseRequest {
    /// Unique operation ID for idempotency (1-128 chars, alphanumeric and hyphens)
    #[validate(length(min = 1, max = 128))]
    pub operation_id: String,

    /// Target SKU ID (must be > 0)
    #[validate(range(min = 1))]
    pub sku_id: u64,

    /// Quantity to decrease (must be > 0)
    #[validate(range(min = 1))]
    pub quantity: i32,
}

/// Request body for POST /v1/inventory/compensate
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CompensateRequest {
    /// Unique operation ID for this compensation
    #[validate(length(min = 1, max = 128))]
    pub operation_id: String,

    /// Operation ID of the decrease to compensate
    #[validate(length(min = 1, max = 128))]
    pub target_operation_id: String,

    /// Target SKU ID
    #[validate(range(min = 1))]
    pub sku_id: u64,

    /// Quantity to compensate (must be > 0, <= original decrease)
    #[validate(range(min = 1))]
    pub quantity: i32,
}

// =============================================================================
// Admin API DTOs
// =============================================================================

/// Query parameters for GET /admin/inventory
#[derive(Debug, Clone, Deserialize, Default)]
pub struct InventoryListQuery {
    /// Filter by SKU ID (exact match)
    pub sku_id: Option<u64>,

    /// Filter by stock status: "all", "out_of_stock", "low_stock", "normal"
    #[serde(default)]
    pub status: Option<StockStatus>,

    /// Sort order: "sku_asc", "quantity_asc", "updated_desc"
    #[serde(default)]
    pub sort: Option<InventorySortOrder>,

    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: u32,

    /// Items per page (max 100)
    #[serde(default = "default_per_page")]
    pub per_page: u32,
}

fn default_page() -> u32 {
    1
}

fn default_per_page() -> u32 {
    20
}

/// Stock status filter
#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StockStatus {
    #[default]
    All,
    OutOfStock,
    LowStock,
    Normal,
}

/// Inventory sort order
#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InventorySortOrder {
    #[default]
    SkuAsc,
    QuantityAsc,
    UpdatedDesc,
}

/// Request body for POST /admin/inventory/{sku_id}/adjustments
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AdjustmentRequest {
    /// Adjustment type: "increase" or "decrease"
    pub adjustment_type: AdjustmentType,

    /// Quantity to adjust (must be > 0)
    #[validate(range(min = 1, max = 2147483647))]
    pub quantity: i32,

    /// Reason for adjustment
    #[validate(length(min = 1, max = 500))]
    pub reason: String,

    /// Last updated timestamp for optimistic lock
    pub last_updated_at: chrono::DateTime<chrono::Utc>,
}

/// Adjustment type
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentType {
    Increase,
    Decrease,
}

/// Query parameters for GET /admin/inventory/{sku_id}/history
#[derive(Debug, Clone, Deserialize, Default)]
pub struct HistoryQuery {
    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: u32,

    /// Items per page (max 100)
    #[serde(default = "default_per_page")]
    pub per_page: u32,
}

// =============================================================================
// ISSUE-009: Ledger API DTOs
// =============================================================================

/// Query parameters for GET /admin/ledger
#[derive(Debug, Clone, Deserialize, Default)]
pub struct LedgerListQuery {
    /// Filter by SKU ID
    pub sku_id: Option<u64>,

    /// Filter by operation types (comma-separated: DECREASE,COMPENSATE,ADJUSTMENT,INITIAL_LOAD)
    pub operation_type: Option<String>,

    /// Start date (ISO 8601)
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,

    /// End date (ISO 8601)
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,

    /// Filter by operation ID (prefix match)
    pub operation_id: Option<String>,

    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: u32,

    /// Items per page (max 100)
    #[serde(default = "default_per_page")]
    pub per_page: u32,
}

// =============================================================================
// ISSUE-010: Idempotency Records API DTOs
// =============================================================================

/// Query parameters for GET /admin/idempotency-records
#[derive(Debug, Clone, Deserialize, Default)]
pub struct IdempotencyListQuery {
    /// Filter by operation ID (exact or prefix match)
    pub operation_id: Option<String>,

    /// Whether operation_id is prefix match
    #[serde(default)]
    pub prefix: bool,

    /// Filter by statuses (comma-separated: APPLIED,SKIPPED,FAILED)
    pub status: Option<String>,

    /// Filter by operation types (comma-separated: DECREASE,COMPENSATE,ADJUSTMENT)
    #[serde(rename = "type")]
    pub operation_type: Option<String>,

    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: u32,

    /// Items per page (max 100)
    #[serde(default = "default_per_page")]
    pub per_page: u32,
}

// =============================================================================
// ISSUE-011: Import API DTOs
// =============================================================================

/// Import type for CSV import
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportType {
    /// Only add new SKUs (skip existing)
    NewOnly,
    /// Overwrite existing SKUs
    Overwrite,
    /// Adjust difference (relative change)
    Adjust,
}

impl Default for ImportType {
    fn default() -> Self {
        Self::NewOnly
    }
}

/// Request body for POST /admin/import/execute
#[derive(Debug, Clone, Deserialize)]
pub struct ImportExecuteRequest {
    /// Import type
    #[serde(default)]
    pub import_type: ImportType,

    /// CSV data (rows from preview)
    pub rows: Vec<ImportRow>,
}

/// Single row in import data
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct ImportRow {
    /// SKU ID
    pub sku_id: u64,

    /// Quantity to set/adjust
    pub quantity: i32,
}

// =============================================================================
// ISSUE-012: Settings API DTOs
// =============================================================================

/// Request body for PUT /admin/settings
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateSettingsRequest {
    /// Low stock threshold (0 or greater)
    #[validate(range(min = 0))]
    pub low_stock_threshold: Option<i32>,

    /// Idempotency TTL in days (1 or greater)
    #[validate(range(min = 1))]
    pub idempotency_ttl_days: Option<i32>,
}
