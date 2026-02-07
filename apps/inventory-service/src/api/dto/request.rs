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
