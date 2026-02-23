//! API error types and HTTP response mapping.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use serde_json::json;

use crate::auth::AuthError;
use crate::service::ServiceError;

use super::dto::ErrorResponse;

/// API error enum with HTTP status code mapping.
#[derive(Debug)]
pub enum ApiError {
    /// 400 Bad Request - Validation errors
    ValidationError(String),

    /// 400 Bad Request - Current password is invalid
    CurrentPasswordInvalid,

    /// 401 Unauthorized - Authentication required or failed
    Unauthorized(String),

    /// 403 Forbidden - Insufficient permissions
    Forbidden(String),

    /// 404 Not Found - SKU not found
    SkuNotFound(u64),

    /// 404 Not Found - Generic not found
    NotFound(String),

    /// 409 Conflict - Operation ID conflict
    OperationIdConflict(String),

    /// 409 Conflict - Concurrency conflict
    ConcurrencyConflict(String),

    /// 422 Unprocessable Entity - Insufficient stock
    InsufficientStock { available: i32, requested: i32 },

    /// 422 Unprocessable Entity - Excessive compensation
    ExcessiveCompensation { original: i32, attempted: i32 },

    /// 422 Unprocessable Entity - Quantity overflow
    QuantityOverflow { current: i32, change: i32 },

    /// 422 Unprocessable Entity - Target operation not found
    TargetOperationNotFound(String),

    /// 422 Unprocessable Entity - Invalid operation type
    InvalidOperationType { expected: String, actual: String },

    /// 422 Unprocessable Entity - Username already exists
    DuplicateUsername { username: String },

    /// 422 Unprocessable Entity - Cannot change your own role
    SelfRoleChange,

    /// 422 Unprocessable Entity - Cannot deactivate yourself
    SelfDeactivation,

    /// 422 Unprocessable Entity - Cannot deactivate last admin
    LastAdminDeactivation,

    /// 422 Unprocessable Entity - SERVICE role is read-only
    ServiceRoleReadonly,

    /// 429 Too Many Requests - Rate limit exceeded
    RateLimitExceeded { retry_after_secs: u64 },

    /// 500 Internal Server Error
    InternalError(String),
}

impl ApiError {
    /// Returns the error code string.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ValidationError(_) => "VALIDATION_ERROR",
            Self::CurrentPasswordInvalid => "CURRENT_PASSWORD_INVALID",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::SkuNotFound(_) => "SKU_NOT_FOUND",
            Self::NotFound(_) => "NOT_FOUND",
            Self::OperationIdConflict(_) => "OPERATION_ID_CONFLICT",
            Self::ConcurrencyConflict(_) => "CONCURRENCY_CONFLICT",
            Self::InsufficientStock { .. } => "INSUFFICIENT_STOCK",
            Self::ExcessiveCompensation { .. } => "EXCESSIVE_COMPENSATION",
            Self::QuantityOverflow { .. } => "QUANTITY_OVERFLOW",
            Self::TargetOperationNotFound(_) => "TARGET_OPERATION_NOT_FOUND",
            Self::InvalidOperationType { .. } => "INVALID_OPERATION_TYPE",
            Self::DuplicateUsername { .. } => "DUPLICATE_USERNAME",
            Self::SelfRoleChange => "SELF_ROLE_CHANGE",
            Self::SelfDeactivation => "SELF_DEACTIVATION",
            Self::LastAdminDeactivation => "LAST_ADMIN_DEACTIVATION",
            Self::ServiceRoleReadonly => "SERVICE_ROLE_READONLY",
            Self::RateLimitExceeded { .. } => "RATE_LIMIT_EXCEEDED",
            Self::InternalError(_) => "INTERNAL_ERROR",
        }
    }

    /// Returns the HTTP status code.
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::ValidationError(_) | Self::CurrentPasswordInvalid => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::SkuNotFound(_) | Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::OperationIdConflict(_) | Self::ConcurrencyConflict(_) => StatusCode::CONFLICT,
            Self::InsufficientStock { .. }
            | Self::ExcessiveCompensation { .. }
            | Self::QuantityOverflow { .. }
            | Self::TargetOperationNotFound(_)
            | Self::InvalidOperationType { .. }
            | Self::DuplicateUsername { .. }
            | Self::SelfRoleChange
            | Self::SelfDeactivation
            | Self::LastAdminDeactivation
            | Self::ServiceRoleReadonly => StatusCode::UNPROCESSABLE_ENTITY,
            Self::RateLimitExceeded { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let code = self.code();

        let message = match &self {
            Self::ValidationError(msg) => msg.clone(),
            Self::CurrentPasswordInvalid => "Current password is incorrect".to_string(),
            Self::Unauthorized(msg) => msg.clone(),
            Self::Forbidden(msg) => msg.clone(),
            Self::SkuNotFound(sku_id) => format!("SKU {} not found", sku_id),
            Self::NotFound(msg) => msg.clone(),
            Self::OperationIdConflict(op_id) => {
                format!("Operation ID {} already used with different parameters", op_id)
            }
            Self::ConcurrencyConflict(msg) => msg.clone(),
            Self::InsufficientStock { available, requested } => {
                format!("Insufficient stock: available={}, requested={}", available, requested)
            }
            Self::ExcessiveCompensation { original, attempted } => {
                format!(
                    "Excessive compensation: original decrease={}, attempted={}",
                    original, attempted
                )
            }
            Self::QuantityOverflow { current, change } => {
                format!("Quantity overflow: current={}, change={}", current, change)
            }
            Self::TargetOperationNotFound(op_id) => {
                format!("Target operation {} not found", op_id)
            }
            Self::InvalidOperationType { expected, actual } => {
                format!("Invalid operation type: expected {}, got {}", expected, actual)
            }
            Self::DuplicateUsername { .. } => "Username is already in use".to_string(),
            Self::SelfRoleChange => "Cannot change your own role".to_string(),
            Self::SelfDeactivation => "Cannot deactivate yourself".to_string(),
            Self::LastAdminDeactivation => "Cannot remove the last active admin".to_string(),
            Self::ServiceRoleReadonly => "SERVICE role users are read-only".to_string(),
            Self::RateLimitExceeded { retry_after_secs } => {
                format!("Rate limit exceeded. Try again in {} seconds", retry_after_secs)
            }
            Self::InternalError(msg) => msg.clone(),
        };

        let body = match self {
            Self::DuplicateUsername { username } => {
                ErrorResponse::new(code, message).with_details(json!({ "username": username }))
            }
            other => ErrorResponse::new(other.code(), message),
        };
        (status, Json(body)).into_response()
    }
}

impl From<ServiceError> for ApiError {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::Validation(msg) => Self::ValidationError(msg),
            ServiceError::SkuNotFound(sku_id) => Self::SkuNotFound(sku_id),
            ServiceError::InsufficientStock { available, requested } => {
                Self::InsufficientStock { available, requested }
            }
            ServiceError::ExcessiveCompensation { original, attempted } => {
                Self::ExcessiveCompensation { original, attempted }
            }
            ServiceError::QuantityOverflow { current, change } => {
                Self::QuantityOverflow { current, change }
            }
            ServiceError::DuplicateOperation(_) => {
                // This is not an error - it's an idempotent replay
                // Should be handled in the handler, not converted to error
                Self::InternalError("Unexpected duplicate operation handling".to_string())
            }
            ServiceError::OperationIdConflict(op_id) => Self::OperationIdConflict(op_id),
            ServiceError::TargetOperationNotFound(op_id) => Self::TargetOperationNotFound(op_id),
            ServiceError::InvalidOperationType { expected, actual } => {
                Self::InvalidOperationType { expected, actual }
            }
            ServiceError::ConcurrencyConflict(msg) => Self::ConcurrencyConflict(msg),
            ServiceError::Database(msg) => Self::InternalError(format!("Database error: {}", msg)),
            ServiceError::Internal(msg) => Self::InternalError(msg),
        }
    }
}

impl From<AuthError> for ApiError {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::InvalidCredentials => Self::Unauthorized("Invalid credentials".to_string()),
            AuthError::TokenExpired => Self::Unauthorized("Token expired".to_string()),
            AuthError::InvalidToken(msg) => Self::Unauthorized(format!("Invalid token: {}", msg)),
            AuthError::TokenRevoked => Self::Unauthorized("Token has been revoked".to_string()),
            AuthError::AccountDisabled => Self::Forbidden("Account is disabled".to_string()),
            AuthError::RateLimitExceeded { retry_after_secs } => {
                Self::RateLimitExceeded { retry_after_secs }
            }
            AuthError::UserNotFound => Self::NotFound("User not found".to_string()),
            AuthError::InsufficientPermissions(msg) => Self::Forbidden(msg),
            AuthError::PasswordValidation(msg) => Self::ValidationError(msg),
            AuthError::CurrentPasswordInvalid => Self::CurrentPasswordInvalid,
            AuthError::DuplicateUsername(username) => Self::DuplicateUsername { username },
            AuthError::ServiceRoleReadonly => Self::ServiceRoleReadonly,
            AuthError::SelfRoleChange => Self::SelfRoleChange,
            AuthError::SelfDeactivation => Self::SelfDeactivation,
            AuthError::LastAdminDeactivation => Self::LastAdminDeactivation,
            AuthError::Internal(msg) => Self::InternalError(msg),
        }
    }
}
