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

/// Inner error details
#[derive(Debug, Clone, Serialize)]
pub struct ErrorDetails {
    /// Error code
    pub code: String,

    /// Human-readable error message
    pub message: String,

    /// Additional error details (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// Error response structure (wrapped in "error" object per API design)
#[derive(Debug, Clone, Serialize)]
pub struct ErrorResponse {
    /// Error object wrapper
    pub error: ErrorDetails,
}

impl ErrorResponse {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            error: ErrorDetails {
                code: code.into(),
                message: message.into(),
                details: None,
            },
        }
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.error.details = Some(details);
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

// =============================================================================
// ISSUE-007: Dashboard API Response DTOs
// =============================================================================

/// Response for GET /admin/dashboard/summary
#[derive(Debug, Clone, Serialize)]
pub struct DashboardSummaryResponse {
    /// Total number of SKUs
    pub total_skus: u64,

    /// Number of out of stock SKUs
    pub out_of_stock_count: u64,

    /// Number of low stock SKUs
    pub low_stock_count: u64,

    /// Low stock threshold used
    pub low_stock_threshold: i32,
}

/// Response for GET /admin/dashboard/alerts
#[derive(Debug, Clone, Serialize)]
pub struct DashboardAlertsResponse {
    /// Out of stock alerts
    pub out_of_stock: Vec<AlertItem>,

    /// Low stock warnings
    pub low_stock: Vec<AlertItem>,

    /// Error count (failed operations)
    pub error_count: u64,
}

/// Single alert item
#[derive(Debug, Clone, Serialize)]
pub struct AlertItem {
    /// SKU ID
    pub sku_id: u64,

    /// Current quantity
    pub quantity: i32,

    /// Last updated timestamp
    pub last_updated_at: DateTime<Utc>,
}

/// Response for GET /admin/dashboard/chart-data
#[derive(Debug, Clone, Serialize)]
pub struct DashboardChartResponse {
    /// Hourly data points
    pub data: Vec<ChartDataPoint>,
}

/// Single data point for chart
#[derive(Debug, Clone, Serialize)]
pub struct ChartDataPoint {
    /// Hour timestamp
    pub hour: DateTime<Utc>,

    /// Number of decrease operations
    pub decrease_count: u64,

    /// Number of compensate operations
    pub compensate_count: u64,
}

// =============================================================================
// ISSUE-009: Ledger API Response DTOs
// =============================================================================

/// Response for GET /admin/ledger
#[derive(Debug, Clone, Serialize)]
pub struct LedgerListResponse {
    /// List of ledger entries
    pub entries: Vec<LedgerEntry>,

    /// Pagination info
    pub pagination: PaginationInfo,
}

/// Single ledger entry (same as HistoryEntry but includes sku_id)
#[derive(Debug, Clone, Serialize)]
pub struct LedgerEntry {
    /// Ledger entry ID
    pub id: u64,

    /// Operation ID
    pub operation_id: String,

    /// Target operation ID (for compensate)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_operation_id: Option<String>,

    /// SKU ID
    pub sku_id: u64,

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

// =============================================================================
// ISSUE-010: Idempotency Records API Response DTOs
// =============================================================================

/// Response for GET /admin/idempotency-records
#[derive(Debug, Clone, Serialize)]
pub struct IdempotencyListResponse {
    /// List of idempotency records
    pub records: Vec<IdempotencyRecordDto>,

    /// Pagination info
    pub pagination: PaginationInfo,
}

/// Single idempotency record
#[derive(Debug, Clone, Serialize)]
pub struct IdempotencyRecordDto {
    /// Operation ID
    pub operation_id: String,

    /// SKU ID
    pub sku_id: u64,

    /// Operation type
    pub operation_type: String,

    /// Quantity
    pub quantity: i32,

    /// Target operation ID (for compensate)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_operation_id: Option<String>,

    /// Status (APPLIED, SKIPPED, or FAILED)
    pub status: String,

    /// Error code (if failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,

    /// Error message (if failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,

    /// Number of times this operation was seen
    pub seen_count: u64,

    /// Created timestamp
    pub created_at: DateTime<Utc>,

    /// Last seen timestamp
    pub last_seen_at: DateTime<Utc>,
}

// =============================================================================
// ISSUE-011: Import API Response DTOs
// =============================================================================

/// Response for POST /admin/import/preview
#[derive(Debug, Clone, Serialize)]
pub struct ImportPreviewResponse {
    /// Preview rows
    pub rows: Vec<ImportPreviewRow>,

    /// Statistics
    pub stats: ImportStats,
}

/// Single preview row
#[derive(Debug, Clone, Serialize)]
pub struct ImportPreviewRow {
    /// Row number (1-indexed)
    pub row_number: u32,

    /// SKU ID
    pub sku_id: u64,

    /// Quantity to import
    pub quantity: i32,

    /// Current quantity (if exists)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_quantity: Option<i32>,

    /// Processing action (new, update, skip, error)
    pub action: String,

    /// Error message (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Import statistics
#[derive(Debug, Clone, Serialize)]
pub struct ImportStats {
    /// Total rows
    pub total: u32,

    /// Valid rows
    pub valid: u32,

    /// Error rows
    pub errors: u32,

    /// Rows to skip
    pub skipped: u32,
}

/// Response for POST /admin/import/execute
#[derive(Debug, Clone, Serialize)]
pub struct ImportExecuteResponse {
    /// Number of successfully processed rows
    pub processed: u32,

    /// Number of failed rows
    pub failed: u32,

    /// Error details (if any)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<ImportError>,
}

/// Single import error
#[derive(Debug, Clone, Serialize)]
pub struct ImportError {
    /// Row number
    pub row_number: u32,

    /// SKU ID
    pub sku_id: u64,

    /// Error message
    pub message: String,
}

// =============================================================================
// ISSUE-012: Settings API Response DTOs
// =============================================================================

/// Response for GET/PUT /admin/settings
#[derive(Debug, Clone, Serialize)]
pub struct SettingsResponse {
    /// Low stock threshold
    pub low_stock_threshold: i32,

    /// Idempotency TTL in days
    pub idempotency_ttl_days: i32,
}
