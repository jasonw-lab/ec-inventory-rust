//! Authentication domain models.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::user::Role;

/// Default issuer for JWT tokens
pub const JWT_ISSUER: &str = "inventory-service";
/// Default audience for JWT tokens
pub const JWT_AUDIENCE: &str = "inventory-api";

/// JWT claims structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
    /// Issuer
    pub iss: String,
    /// Audience
    pub aud: String,
    /// Subject (user ID)
    pub sub: Uuid,
    /// Username
    pub username: String,
    /// User role
    pub role: Role,
    /// Issued at (Unix timestamp)
    pub iat: i64,
    /// Expiration (Unix timestamp)
    pub exp: i64,
    /// JWT ID (unique identifier for this token)
    pub jti: String,
    /// Token type: "access" or "refresh"
    #[serde(rename = "type")]
    pub token_type: TokenType,
}

/// Token type enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    /// Access token for API authentication
    Access,
    /// Refresh token for obtaining new access tokens
    Refresh,
}

impl AuthClaims {
    /// Creates new access token claims.
    pub fn new_access(user_id: Uuid, username: String, role: Role, ttl_secs: u64) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            iss: JWT_ISSUER.to_string(),
            aud: JWT_AUDIENCE.to_string(),
            sub: user_id,
            username,
            role,
            iat: now,
            exp: now + ttl_secs as i64,
            jti: Uuid::new_v4().to_string(),
            token_type: TokenType::Access,
        }
    }

    /// Creates new refresh token claims.
    pub fn new_refresh(user_id: Uuid, username: String, role: Role, ttl_secs: u64) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            iss: JWT_ISSUER.to_string(),
            aud: JWT_AUDIENCE.to_string(),
            sub: user_id,
            username,
            role,
            iat: now,
            exp: now + ttl_secs as i64,
            jti: Uuid::new_v4().to_string(),
            token_type: TokenType::Refresh,
        }
    }

    /// Checks if the token is expired.
    pub fn is_expired(&self) -> bool {
        chrono::Utc::now().timestamp() > self.exp
    }
}
