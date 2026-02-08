//! API response DTOs.

use chrono::{DateTime, Utc};
use serde::Serialize;

/// Response for POST /v1/inventory/decrease
#[derive(Debug, Clone, Serialize)]
pub struct DecreaseResponse {
    /// Operation ID
    pub operation_id: String,

    /// SKU ID
    pub sku_id: u64,

    /// Result status: "applied" or "replayed"
    pub result: String,

    /// Current quantity after operation
    pub current_quantity: i32,

    /// Timestamp when the operation was processed
    pub processed_at: DateTime<Utc>,
}

/// Response for POST /v1/inventory/compensate
#[derive(Debug, Clone, Serialize)]
pub struct CompensateResponse {
    /// Operation ID
    pub operation_id: String,

    /// Target operation ID being compensated
    pub target_operation_id: String,

    /// SKU ID
    pub sku_id: u64,

    /// Result status: "applied" or "replayed"
    pub result: String,

    /// Current quantity after operation
    pub current_quantity: i32,

    /// Timestamp when the operation was processed
    pub processed_at: DateTime<Utc>,
}

/// Response for GET /v1/inventory/{sku_id}
#[derive(Debug, Clone, Serialize)]
pub struct InventoryResponse {
    /// SKU ID
    pub sku_id: u64,

    /// Current available quantity
    pub quantity: i32,

    /// Last update timestamp
    pub last_updated_at: DateTime<Utc>,
}

/// Error response structure
#[derive(Debug, Clone, Serialize)]
pub struct ErrorResponse {
    /// Error code
    pub code: String,

    /// Human-readable error message
    pub message: String,

    /// Additional error details (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl ErrorResponse {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

// =============================================================================
// Admin API Response DTOs
// =============================================================================

/// Response for GET /admin/inventory
#[derive(Debug, Clone, Serialize)]
pub struct InventoryListResponse {
    /// List of inventory items
    pub items: Vec<InventoryListItem>,

    /// Pagination info
    pub pagination: PaginationInfo,
}

/// Single item in inventory list
#[derive(Debug, Clone, Serialize)]
pub struct InventoryListItem {
    /// SKU ID
    pub sku_id: u64,

    /// Current quantity
    pub quantity: i32,

    /// Stock status
    pub status: String,

    /// Created timestamp
    pub created_at: DateTime<Utc>,

    /// Last updated timestamp
    pub last_updated_at: DateTime<Utc>,
}

/// Pagination information
#[derive(Debug, Clone, Serialize)]
pub struct PaginationInfo {
    /// Current page (1-indexed)
    pub page: u32,

    /// Items per page
    pub per_page: u32,

    /// Total number of items
    pub total_items: u64,

    /// Total number of pages
    pub total_pages: u32,
}

/// Response for GET /admin/inventory/{sku_id}
#[derive(Debug, Clone, Serialize)]
pub struct InventoryDetailResponse {
    /// SKU ID
    pub sku_id: u64,

    /// Current quantity
    pub quantity: i32,

    /// Stock status
    pub status: String,

    /// Created timestamp
    pub created_at: DateTime<Utc>,

    /// Last updated timestamp
    pub last_updated_at: DateTime<Utc>,
}

/// Response for POST /admin/inventory/{sku_id}/adjustments
#[derive(Debug, Clone, Serialize)]
pub struct AdjustmentResponse {
    /// Generated operation ID
    pub operation_id: String,

    /// SKU ID
    pub sku_id: u64,

    /// Adjustment type
    pub adjustment_type: String,

    /// Quantity adjusted
    pub quantity: i32,

    /// Quantity before adjustment
    pub before_quantity: i32,

    /// Quantity after adjustment
    pub after_quantity: i32,

    /// Reason for adjustment
    pub reason: String,

    /// Timestamp when adjustment was made
    pub adjusted_at: DateTime<Utc>,
}

/// Response for GET /admin/inventory/{sku_id}/history
#[derive(Debug, Clone, Serialize)]
pub struct HistoryListResponse {
    /// List of history entries
    pub entries: Vec<HistoryEntry>,

    /// Pagination info
    pub pagination: PaginationInfo,
}

/// Single history entry
#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    /// Ledger entry ID
    pub id: u64,

    /// Operation ID
    pub operation_id: String,

    /// Target operation ID (for compensate)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_operation_id: Option<String>,

    /// Operation type
    pub operation_type: String,

    /// Change amount (negative for decrease)
    pub change_amount: i32,

    /// Quantity before the change
    pub before_quantity: i32,

    /// Quantity after the change
    pub after_quantity: i32,

    /// Reason for adjustment (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,

    /// Timestamp of the change
    pub created_at: DateTime<Utc>,
}
