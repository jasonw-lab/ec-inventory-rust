//! Authentication DTOs.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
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

/// Query parameters for GET /v1/admin/users
#[derive(Debug, Clone, Deserialize, Default)]
pub struct UserListQuery {
    /// Filter by role
    pub role: Option<String>,

    /// Filter by active status
    #[serde(default, deserialize_with = "deserialize_optional_bool")]
    pub is_active: Option<bool>,

    /// Page number (1-based)
    #[serde(default = "default_page")]
    pub page: u64,

    /// Items per page
    #[serde(default = "default_per_page")]
    pub per_page: u64,
}

fn default_page() -> u64 {
    1
}

fn default_per_page() -> u64 {
    20
}

fn deserialize_optional_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    match raw.as_deref() {
        None => Ok(None),
        Some("") => Ok(None),
        Some(s) => match s.to_ascii_lowercase().as_str() {
            "true" | "1" => Ok(Some(true)),
            "false" | "0" => Ok(Some(false)),
            _ => Err(serde::de::Error::custom(
                "is_active must be 'true' or 'false'",
            )),
        },
    }
}

/// User item in list response
#[derive(Debug, Clone, Serialize)]
pub struct UserListItem {
    /// User ID
    pub id: Uuid,

    /// Username
    pub username: String,

    /// User role
    pub role: String,

    /// Is active
    pub is_active: bool,

    /// Account creation timestamp
    pub created_at: DateTime<Utc>,

    /// Updated timestamp
    pub updated_at: DateTime<Utc>,

    /// Last login timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_login_at: Option<DateTime<Utc>>,
}

/// Pagination info for list responses
#[derive(Debug, Clone, Serialize)]
pub struct UserPagination {
    /// Current page number
    pub current_page: u64,

    /// Items per page
    pub per_page: u64,

    /// Total number of items
    pub total_items: u64,

    /// Total number of pages
    pub total_pages: u64,
}

/// Response for GET /v1/admin/users
#[derive(Debug, Clone, Serialize)]
pub struct UserListResponse {
    /// List of users
    pub items: Vec<UserListItem>,

    /// Pagination info
    pub pagination: UserPagination,
}
