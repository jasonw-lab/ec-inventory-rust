//! Handler for POST /v1/inventory/decrease

use axum::{extract::State, Json};
use tracing::instrument;
use validator::Validate;

use crate::api::dto::{DecreaseRequest, DecreaseResponse};
use crate::api::error::ApiError;
use crate::domain::{OperationId, SkuId};

use super::super::routes::AppState;

/// Handle inventory decrease request.
#[instrument(skip(state, request), fields(operation_id = %request.operation_id, sku_id = request.sku_id))]
pub async fn handle_decrease(
    State(state): State<AppState>,
    Json(request): Json<DecreaseRequest>,
) -> Result<Json<DecreaseResponse>, ApiError> {
    // Validate request
    request
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Parse domain types
    let operation_id = OperationId::new(&request.operation_id)
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;
    let sku_id =
        SkuId::new(request.sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Execute service
    let result = state
        .inventory_service
        .decrease(operation_id, sku_id, request.quantity)
        .await?;

    // Build response
    let response = DecreaseResponse {
        operation_id: result.operation_id,
        sku_id: result.sku_id,
        result: if result.is_replay {
            "replayed".to_string()
        } else {
            "applied".to_string()
        },
        current_quantity: result.current_quantity,
        processed_at: result.processed_at,
    };

    Ok(Json(response))
}
