//! User profile handlers.

use axum::{extract::State, http::StatusCode, Json};
use validator::Validate;

use crate::api::dto::{ChangePasswordRequest, ChangePasswordResponse, UserProfileResponse};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::AuthClaims;

/// GET /v1/admin/users/me
/// Gets the current user's profile.
pub async fn handle_get_me(
    State(state): State<AppState>,
    claims: AuthClaims,
) -> Result<Json<UserProfileResponse>, ApiError> {
    let user_info = state
        .auth_service
        .get_me(claims.sub)
        .await
        .map_err(ApiError::from)?;

    let response = UserProfileResponse {
        id: user_info.id,
        username: user_info.username,
        role: user_info.role.to_string(),
        created_at: user_info.created_at,
        last_login_at: user_info.last_login_at,
    };

    Ok(Json(response))
}

/// PUT /v1/admin/users/me/password
/// Changes the current user's password.
pub async fn handle_change_password(
    State(state): State<AppState>,
    claims: AuthClaims,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<(StatusCode, Json<ChangePasswordResponse>), ApiError> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let result = state
        .auth_service
        .change_password(claims.sub, &req.current_password, &req.new_password)
        .await
        .map_err(ApiError::from)?;

    let response = ChangePasswordResponse {
        message: "Password changed successfully".to_string(),
        sessions_invalidated: result.sessions_invalidated,
    };

    Ok((StatusCode::OK, Json(response)))
}
