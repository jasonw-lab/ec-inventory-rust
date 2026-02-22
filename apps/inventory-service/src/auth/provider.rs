//! Authentication provider trait.

use async_trait::async_trait;

use crate::domain::AuthClaims;

use super::error::AuthError;

/// Trait for JWT token operations.
#[async_trait]
pub trait AuthProvider: Send + Sync {
    /// Generates an access token for the given claims.
    fn generate_access_token(&self, claims: &AuthClaims) -> Result<String, AuthError>;

    /// Generates a refresh token for the given claims.
    fn generate_refresh_token(&self, claims: &AuthClaims) -> Result<String, AuthError>;

    /// Validates an access token and returns the claims.
    fn validate_access_token(&self, token: &str) -> Result<AuthClaims, AuthError>;

    /// Validates a refresh token and returns the claims.
    fn validate_refresh_token(&self, token: &str) -> Result<AuthClaims, AuthError>;

    /// Adds a token to the blacklist (for logout).
    async fn blacklist_token(&self, jti: &str, ttl_secs: u64) -> Result<(), AuthError>;

    /// Checks if a token is blacklisted.
    async fn is_blacklisted(&self, jti: &str) -> Result<bool, AuthError>;

    /// Returns the access token TTL in seconds.
    fn access_token_ttl_secs(&self) -> u64;

    /// Returns the refresh token TTL in seconds.
    fn refresh_token_ttl_secs(&self) -> u64;
}
