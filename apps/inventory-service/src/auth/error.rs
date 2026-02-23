//! Authentication error types.

use thiserror::Error;

/// Authentication errors.
#[derive(Debug, Error)]
pub enum AuthError {
    /// Invalid credentials (username or password)
    #[error("Invalid credentials")]
    InvalidCredentials,

    /// Token is expired
    #[error("Token expired")]
    TokenExpired,

    /// Token is invalid (malformed, wrong signature, etc.)
    #[error("Invalid token: {0}")]
    InvalidToken(String),

    /// Token has been revoked/blacklisted
    #[error("Token revoked")]
    TokenRevoked,

    /// User account is disabled
    #[error("Account disabled")]
    AccountDisabled,

    /// Rate limit exceeded
    #[error("Rate limit exceeded. Try again in {retry_after_secs} seconds")]
    RateLimitExceeded { retry_after_secs: u64 },

    /// User not found
    #[error("User not found")]
    UserNotFound,

    /// Insufficient permissions
    #[error("Insufficient permissions: {0}")]
    InsufficientPermissions(String),

    /// Password does not meet requirements
    #[error("Password validation failed: {0}")]
    PasswordValidation(String),

    /// Current password is invalid (for password change)
    #[error("Current password is incorrect")]
    CurrentPasswordInvalid,

    /// Username is already in use
    #[error("Duplicate username: {0}")]
    DuplicateUsername(String),

    /// Cannot edit SERVICE role users
    #[error("SERVICE role is read-only")]
    ServiceRoleReadonly,

    /// Cannot change your own role
    #[error("Cannot change your own role")]
    SelfRoleChange,

    /// Cannot deactivate yourself
    #[error("Cannot deactivate yourself")]
    SelfDeactivation,

    /// Cannot remove the last active admin
    #[error("Cannot remove last active admin")]
    LastAdminDeactivation,

    /// Internal error
    #[error("Internal authentication error: {0}")]
    Internal(String),
}
