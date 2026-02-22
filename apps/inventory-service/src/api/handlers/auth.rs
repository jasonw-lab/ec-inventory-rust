//! Authentication handlers.

use axum::{extract::State, http::StatusCode, Json};
use validator::Validate;

use crate::api::dto::{
    LoginRequest, LoginResponse, RefreshRequest, RefreshResponse,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::AuthClaims;

/// POST /auth/login
/// Authenticates a user and returns access/refresh tokens.
pub async fn handle_login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<(StatusCode, Json<LoginResponse>), ApiError> {
    // Validate request
    req.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Authenticate
    let token_pair = state
        .auth_service
        .login(&req.username, &req.password)
        .await
        .map_err(ApiError::from)?;

    let response = LoginResponse {
        access_token: token_pair.access_token,
        refresh_token: token_pair.refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: token_pair.expires_in,
    };

    Ok((StatusCode::OK, Json(response)))
}

/// POST /auth/refresh
/// Refreshes an access token using a refresh token.
pub async fn handle_refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<(StatusCode, Json<RefreshResponse>), ApiError> {
    // Validate request
    req.validate().map_err(|e| ApiError::ValidationError(e.to_string()))?;

    // Refresh tokens
    let token_pair = state
        .auth_service
        .refresh(&req.refresh_token)
        .await
        .map_err(ApiError::from)?;

    let response = RefreshResponse {
        access_token: token_pair.access_token,
        refresh_token: token_pair.refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: token_pair.expires_in,
    };

    Ok((StatusCode::OK, Json(response)))
}

/// POST /auth/logout
/// Logs out the current user by invalidating their tokens.
pub async fn handle_logout(
    State(state): State<AppState>,
    claims: AuthClaims,
) -> Result<StatusCode, ApiError> {
    state
        .auth_service
        .logout(&claims)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}
