//! Handler for POST /v1/inventory/compensate

use axum::{extract::State, Json};
use tracing::instrument;
use validator::Validate;

use crate::api::dto::{CompensateRequest, CompensateResponse};
use crate::api::error::ApiError;
use crate::domain::{OperationId, SkuId};

use super::super::routes::AppState;

/// Handle inventory compensate request.
#[instrument(skip(state, request), fields(operation_id = %request.operation_id, target_operation_id = %request.target_operation_id, sku_id = request.sku_id))]
pub async fn handle_compensate(
    State(state): State<AppState>,
    Json(request): Json<CompensateRequest>,
) -> Result<Json<CompensateResponse>, ApiError> {
    // Validate request
    request
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Parse domain types
    let operation_id = OperationId::new(&request.operation_id)
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;
    let target_operation_id = OperationId::new(&request.target_operation_id)
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;
    let sku_id =
        SkuId::new(request.sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Execute service
    let result = state
        .inventory_service
        .compensate(operation_id, target_operation_id, sku_id, request.quantity)
        .await?;

    // Build response
    let response = CompensateResponse {
        operation_id: result.operation_id,
        target_operation_id: result.target_operation_id,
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
