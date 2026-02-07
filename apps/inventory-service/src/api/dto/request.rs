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
