//! User domain model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User role enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    /// Administrator with full access
    Admin,
    /// Operator with limited access
    Operator,
    /// Viewer with read-only access
    Viewer,
    /// Service account (read-only / managed outside of admin APIs)
    Service,
}

impl Role {
    /// Returns the string representation of the role.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Operator => "OPERATOR",
            Self::Viewer => "VIEWER",
            Self::Service => "SERVICE",
        }
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for Role {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "ADMIN" => Ok(Self::Admin),
            "OPERATOR" => Ok(Self::Operator),
            "VIEWER" => Ok(Self::Viewer),
            "SERVICE" => Ok(Self::Service),
            _ => Err(format!("Unknown role: {}", s)),
        }
    }
}

/// User domain entity.
#[derive(Debug, Clone)]
pub struct User {
    /// Unique user ID (UUID)
    pub id: Uuid,
    /// Username for login
    pub username: String,
    /// Argon2id password hash
    pub password_hash: String,
    /// User role
    pub role: Role,
    /// Whether the user account is active
    pub is_active: bool,
    /// Account creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Last login timestamp
    pub last_login_at: Option<DateTime<Utc>>,
    /// Tokens issued before this timestamp are invalid (for bulk token revocation)
    pub tokens_invalid_before: Option<DateTime<Utc>>,
}

impl User {
    /// Creates a new user with the given parameters.
    pub fn new(username: String, password_hash: String, role: Role) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            username,
            password_hash,
            role,
            is_active: true,
            created_at: now,
            updated_at: now,
            last_login_at: None,
            tokens_invalid_before: None,
        }
    }
}

/// Refresh token entity for token rotation.
#[derive(Debug, Clone)]
pub struct RefreshToken {
    /// Token ID (SHA256 hash of token value)
    pub token_hash: String,
    /// User ID this token belongs to
    pub user_id: Uuid,
    /// Token expiration timestamp
    pub expires_at: DateTime<Utc>,
    /// Token creation timestamp
    pub created_at: DateTime<Utc>,
    /// Whether the token has been revoked
    pub is_revoked: bool,
    /// Timestamp when the token was revoked (for grace period)
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Grace period for token rotation (30 seconds per ADR-009)
pub const REFRESH_TOKEN_GRACE_PERIOD_SECS: i64 = 30;

impl RefreshToken {
    /// Creates a new refresh token.
    pub fn new(token_hash: String, user_id: Uuid, expires_at: DateTime<Utc>) -> Self {
        Self {
            token_hash,
            user_id,
            expires_at,
            created_at: Utc::now(),
            is_revoked: false,
            revoked_at: None,
        }
    }

    /// Checks if the token is expired.
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Checks if the token is within the grace period after revocation.
    pub fn is_within_grace_period(&self) -> bool {
        if let Some(revoked_at) = self.revoked_at {
            let grace_end = revoked_at + chrono::Duration::seconds(REFRESH_TOKEN_GRACE_PERIOD_SECS);
            Utc::now() <= grace_end
        } else {
            false
        }
    }

    /// Checks if the token is valid (not expired and either not revoked or within grace period).
    pub fn is_valid(&self) -> bool {
        if self.is_expired() {
            return false;
        }
        !self.is_revoked || self.is_within_grace_period()
    }
}
