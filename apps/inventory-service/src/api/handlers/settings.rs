//! Settings API handlers (ISSUE-012).

use axum::{extract::State, Json};
use validator::Validate;

use crate::api::dto::{SettingsResponse, UpdateSettingsRequest};
use crate::api::error::ApiError;
use crate::api::routes::AppState;

/// GET /admin/settings
/// Gets current system settings.
pub async fn handle_get_settings(
    State(state): State<AppState>,
) -> Result<Json<SettingsResponse>, ApiError> {
    let settings = state.settings.read().await;

    Ok(Json(SettingsResponse {
        low_stock_threshold: settings.low_stock_threshold,
        idempotency_ttl_days: settings.idempotency_ttl_days,
    }))
}

/// PUT /admin/settings
/// Updates system settings.
pub async fn handle_update_settings(
    State(state): State<AppState>,
    Json(request): Json<UpdateSettingsRequest>,
) -> Result<Json<SettingsResponse>, ApiError> {
    // Validate request
    request
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let mut settings = state.settings.write().await;

    // Update only provided fields
    if let Some(threshold) = request.low_stock_threshold {
        settings.low_stock_threshold = threshold;
    }

    if let Some(ttl) = request.idempotency_ttl_days {
        settings.idempotency_ttl_days = ttl;
    }

    Ok(Json(SettingsResponse {
        low_stock_threshold: settings.low_stock_threshold,
        idempotency_ttl_days: settings.idempotency_ttl_days,
    }))
}
