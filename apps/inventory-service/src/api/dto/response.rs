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
