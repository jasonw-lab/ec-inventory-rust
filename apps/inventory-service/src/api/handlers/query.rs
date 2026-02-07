//! Handler for GET /v1/inventory/{sku_id}

use axum::{
    extract::{Path, State},
    http::header,
    response::IntoResponse,
    Json,
};
use tracing::instrument;

use crate::api::dto::InventoryResponse;
use crate::api::error::ApiError;
use crate::domain::SkuId;

use super::super::routes::AppState;

/// Handle inventory query request.
#[instrument(skip(state), fields(sku_id = sku_id))]
pub async fn handle_get_inventory(
    State(state): State<AppState>,
    Path(sku_id): Path<u64>,
) -> Result<impl IntoResponse, ApiError> {
    // Parse domain type
    let sku_id = SkuId::new(sku_id).map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Execute service
    let result = state.inventory_service.get_inventory(sku_id).await?;

    // Build response with no-cache headers
    let response = InventoryResponse {
        sku_id: result.sku_id,
        quantity: result.quantity,
        last_updated_at: result.last_updated_at,
    };

    Ok((
        [
            (header::CACHE_CONTROL, "no-store, no-cache"),
            (header::PRAGMA, "no-cache"),
        ],
        Json(response),
    ))
}
