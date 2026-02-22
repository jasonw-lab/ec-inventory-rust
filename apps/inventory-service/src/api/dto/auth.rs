//! Authentication DTOs.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Request body for POST /auth/login
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct LoginRequest {
    /// Username
    #[validate(length(min = 1, max = 64))]
    pub username: String,

    /// Password
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}

/// Response for POST /auth/login
#[derive(Debug, Clone, Serialize)]
pub struct LoginResponse {
    /// Access token
    pub access_token: String,

    /// Refresh token
    pub refresh_token: String,

    /// Token type (always "Bearer")
    pub token_type: String,

    /// Access token lifetime in seconds
    pub expires_in: u64,
}

/// Request body for POST /auth/refresh
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct RefreshRequest {
    /// Refresh token
    #[validate(length(min = 1))]
    pub refresh_token: String,
}

/// Response for POST /auth/refresh
#[derive(Debug, Clone, Serialize)]
pub struct RefreshResponse {
    /// New access token
    pub access_token: String,

    /// New refresh token (token rotation)
    pub refresh_token: String,

    /// Token type (always "Bearer")
    pub token_type: String,

    /// Access token lifetime in seconds
    pub expires_in: u64,
}

/// Response for GET /v1/admin/users/me
#[derive(Debug, Clone, Serialize)]
pub struct UserProfileResponse {
    /// User ID
    pub id: Uuid,

    /// Username
    pub username: String,

    /// User role
    pub role: String,

    /// Account creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last login timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_login_at: Option<DateTime<Utc>>,
}

/// Request body for PUT /v1/admin/users/me/password
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    /// Current password
    #[validate(length(min = 1, max = 128))]
    pub current_password: String,

    /// New password (min 8 characters)
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

/// Response for PUT /v1/admin/users/me/password
#[derive(Debug, Clone, Serialize)]
pub struct ChangePasswordResponse {
    /// Success message
    pub message: String,

    /// Number of sessions invalidated
    pub sessions_invalidated: u64,
}
