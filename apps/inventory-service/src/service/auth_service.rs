//! Authentication service.

use std::sync::Arc;

use chrono::{Duration, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::{hash_password, verify_password, AuthError, AuthProvider, RateLimiter};
use crate::domain::{AuthClaims, RefreshToken, Role, TokenType, User};
use crate::repository::{RefreshTokenRepository, UserListQuery, UserListResult, UserRepository};

/// Token pair returned after successful authentication.
#[derive(Debug, Clone)]
pub struct TokenPair {
    /// Access token for API authentication
    pub access_token: String,
    /// Refresh token for obtaining new access tokens
    pub refresh_token: String,
    /// Access token lifetime in seconds
    pub expires_in: u64,
}

/// User info returned from profile endpoint.
#[derive(Debug, Clone)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub role: Role,
    pub is_active: bool,
    pub created_at: chrono::DateTime<Utc>,
    pub last_login_at: Option<chrono::DateTime<Utc>>,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
            is_active: user.is_active,
            created_at: user.created_at,
            last_login_at: user.last_login_at,
        }
    }
}

/// Result of password change operation.
#[derive(Debug, Clone)]
pub struct ChangePasswordResult {
    /// Number of sessions invalidated
    pub sessions_invalidated: u64,
}

/// Authentication service.
pub struct AuthService<U, R, P>
where
    U: UserRepository,
    R: RefreshTokenRepository,
    P: AuthProvider,
{
    user_repo: Arc<U>,
    refresh_token_repo: Arc<R>,
    auth_provider: Arc<P>,
    rate_limiter: Arc<RateLimiter>,
}

impl<U, R, P> AuthService<U, R, P>
where
    U: UserRepository,
    R: RefreshTokenRepository,
    P: AuthProvider,
{
    /// Creates a new authentication service.
    pub fn new(
        user_repo: Arc<U>,
        refresh_token_repo: Arc<R>,
        auth_provider: Arc<P>,
        rate_limiter: Arc<RateLimiter>,
    ) -> Self {
        Self {
            user_repo,
            refresh_token_repo,
            auth_provider,
            rate_limiter,
        }
    }

    /// Authenticates a user and returns a token pair.
    pub async fn login(&self, username: &str, password: &str) -> Result<TokenPair, AuthError> {
        // Check rate limit
        self.rate_limiter.check_rate_limit(username).await?;

        // Find user
        let user = self
            .user_repo
            .find_by_username(username)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::InvalidCredentials)?;

        // Verify password
        let is_valid = verify_password(password, &user.password_hash)?;
        if !is_valid {
            // Record failed attempt
            self.rate_limiter.record_failure(username).await?;
            return Err(AuthError::InvalidCredentials);
        }

        // Check if account is active
        if !user.is_active {
            return Err(AuthError::AccountDisabled);
        }

        // Clear rate limit on successful login
        self.rate_limiter.clear(username).await?;

        // Update last login
        self.user_repo
            .update_last_login(user.id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        // Generate tokens
        self.generate_token_pair(&user).await
    }

    /// Refreshes an access token using a refresh token.
    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenPair, AuthError> {
        // Validate refresh token
        let claims = self.auth_provider.validate_refresh_token(refresh_token)?;

        // Check if token is blacklisted
        if self.auth_provider.is_blacklisted(&claims.jti).await? {
            return Err(AuthError::TokenRevoked);
        }

        // Verify token type
        if claims.token_type != TokenType::Refresh {
            return Err(AuthError::InvalidToken("Expected refresh token".to_string()));
        }

        // Hash the token to look up in database
        let token_hash = hash_token(refresh_token);

        // Find refresh token in database
        let stored_token = self
            .refresh_token_repo
            .find_by_hash(&token_hash)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::TokenRevoked)?;

        // Check if token is valid
        if !stored_token.is_valid() {
            return Err(AuthError::TokenRevoked);
        }

        // Find user
        let user = self
            .user_repo
            .find_by_id(claims.sub)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        // Check if account is active
        if !user.is_active {
            return Err(AuthError::AccountDisabled);
        }

        // Check if token was issued before tokens_invalid_before (bulk revocation)
        if let Some(invalid_before) = user.tokens_invalid_before {
            if claims.iat < invalid_before.timestamp() {
                return Err(AuthError::TokenRevoked);
            }
        }

        // Revoke old refresh token (token rotation)
        self.refresh_token_repo
            .revoke(&token_hash)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        // Generate new token pair
        self.generate_token_pair(&user).await
    }

    /// Logs out a user by blacklisting their tokens.
    pub async fn logout(&self, access_token_claims: &AuthClaims) -> Result<(), AuthError> {
        // Blacklist the access token
        let remaining_ttl = (access_token_claims.exp - Utc::now().timestamp()).max(0) as u64;
        self.auth_provider
            .blacklist_token(&access_token_claims.jti, remaining_ttl)
            .await?;

        // Revoke all refresh tokens for the user
        self.refresh_token_repo
            .revoke_all_for_user(access_token_claims.sub)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(())
    }

    /// Gets the current user's profile.
    pub async fn get_me(&self, user_id: Uuid) -> Result<UserInfo, AuthError> {
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        Ok(user.into())
    }

    /// Lists all users (admin only).
    pub async fn list_users(&self, query: UserListQuery) -> Result<UserListResult, AuthError> {
        self.user_repo
            .find_all(query)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))
    }

    /// Creates a new user (admin only).
    pub async fn create_user(
        &self,
        username: &str,
        password: &str,
        role: Role,
    ) -> Result<User, AuthError> {
        if role == Role::Service {
            return Err(AuthError::InsufficientPermissions(
                "SERVICE role cannot be created via API".to_string(),
            ));
        }

        if password.len() < 8 {
            return Err(AuthError::PasswordValidation(
                "Password must be at least 8 characters".to_string(),
            ));
        }

        let existing = self
            .user_repo
            .find_by_username(username)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;
        if existing.is_some() {
            return Err(AuthError::DuplicateUsername(username.to_string()));
        }

        let password_hash = hash_password(password)?;
        let user = User::new(username.to_string(), password_hash, role);

        self.user_repo
            .create(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(user)
    }

    /// Updates a user's role and/or active status (admin only).
    pub async fn update_user(
        &self,
        actor_user_id: Uuid,
        target_user_id: Uuid,
        role: Option<Role>,
        is_active: Option<bool>,
    ) -> Result<User, AuthError> {
        let mut user = self
            .user_repo
            .find_by_id(target_user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        if user.role == Role::Service {
            return Err(AuthError::ServiceRoleReadonly);
        }

        // Reject setting SERVICE via API.
        if role == Some(Role::Service) {
            return Err(AuthError::ServiceRoleReadonly);
        }

        // Self constraints
        if actor_user_id == target_user_id {
            if let Some(new_role) = role {
                if new_role != user.role {
                    return Err(AuthError::SelfRoleChange);
                }
            }
            if let Some(false) = is_active {
                if user.is_active {
                    return Err(AuthError::SelfDeactivation);
                }
            }
        }

        // Last admin protection: prevent losing the last active admin.
        let will_be_active = is_active.unwrap_or(user.is_active);
        let will_be_admin = role.unwrap_or(user.role) == Role::Admin;
        let is_current_active_admin = user.is_active && user.role == Role::Admin;
        let will_stop_being_active_admin = is_current_active_admin && !(will_be_active && will_be_admin);

        if will_stop_being_active_admin {
            let active_admins = self
                .user_repo
                .count_active_admins()
                .await
                .map_err(|e| AuthError::Internal(e.to_string()))?;
            if active_admins <= 1 {
                return Err(AuthError::LastAdminDeactivation);
            }
        }

        let mut invalidate_sessions = false;

        if let Some(new_role) = role {
            if new_role != user.role {
                user.role = new_role;
                invalidate_sessions = true;
            }
        }
        if let Some(active) = is_active {
            if active != user.is_active {
                user.is_active = active;
                if !active {
                    // Deactivation must immediately cut sessions.
                    invalidate_sessions = true;
                }
            }
        }

        if invalidate_sessions {
            user.tokens_invalid_before = Some(Utc::now());
        }

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        if invalidate_sessions {
            self.refresh_token_repo
                .revoke_all_for_user(target_user_id)
                .await
                .map_err(|e| AuthError::Internal(e.to_string()))?;
        }

        let updated = self
            .user_repo
            .find_by_id(target_user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        Ok(updated)
    }

    /// Resets a user's password (admin only).
    pub async fn reset_user_password(
        &self,
        target_user_id: Uuid,
        new_password: &str,
    ) -> Result<bool, AuthError> {
        if new_password.len() < 8 {
            return Err(AuthError::PasswordValidation(
                "Password must be at least 8 characters".to_string(),
            ));
        }

        let mut user = self
            .user_repo
            .find_by_id(target_user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        if user.role == Role::Service {
            return Err(AuthError::ServiceRoleReadonly);
        }

        let new_hash = hash_password(new_password)?;
        user.password_hash = new_hash;
        user.tokens_invalid_before = Some(Utc::now());

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        let revoked = self
            .refresh_token_repo
            .revoke_all_for_user(target_user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(revoked > 0)
    }

    /// Changes a user's password.
    pub async fn change_password(
        &self,
        user_id: Uuid,
        current_password: &str,
        new_password: &str,
    ) -> Result<ChangePasswordResult, AuthError> {
        // Validate new password length
        if new_password.len() < 8 {
            return Err(AuthError::PasswordValidation(
                "Password must be at least 8 characters".to_string(),
            ));
        }

        // Find user
        let mut user = self
            .user_repo
            .find_by_id(user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or(AuthError::UserNotFound)?;

        // Verify current password
        let is_valid = verify_password(current_password, &user.password_hash)?;
        if !is_valid {
            return Err(AuthError::CurrentPasswordInvalid);
        }

        // Hash new password
        let new_hash = hash_password(new_password)?;
        user.password_hash = new_hash;

        // Set tokens_invalid_before to invalidate all existing tokens
        user.tokens_invalid_before = Some(Utc::now());

        // Update user
        self.user_repo
            .update(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        // Revoke all refresh tokens (force re-login)
        let sessions_invalidated = self
            .refresh_token_repo
            .revoke_all_for_user(user_id)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(ChangePasswordResult {
            sessions_invalidated,
        })
    }

    /// Ensures an admin user exists (for initial setup).
    pub async fn ensure_admin_user(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(), AuthError> {
        // Check if user already exists
        let existing = self
            .user_repo
            .find_by_username(username)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        if existing.is_some() {
            tracing::info!("Admin user '{}' already exists", username);
            return Ok(());
        }

        // Create admin user
        let password_hash = hash_password(password)?;
        let user = User::new(username.to_string(), password_hash, Role::Admin);

        self.user_repo
            .create(&user)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        tracing::info!("Created initial admin user '{}'", username);
        Ok(())
    }

    async fn generate_token_pair(&self, user: &User) -> Result<TokenPair, AuthError> {
        let access_token_ttl = self.auth_provider.access_token_ttl_secs();

        // Generate access token
        let access_claims = AuthClaims::new_access(
            user.id,
            user.username.clone(),
            user.role,
            access_token_ttl,
        );
        let access_token = self.auth_provider.generate_access_token(&access_claims)?;

        // Generate refresh token
        let refresh_claims = AuthClaims::new_refresh(
            user.id,
            user.username.clone(),
            user.role,
            self.auth_provider.refresh_token_ttl_secs(),
        );
        let refresh_token = self.auth_provider.generate_refresh_token(&refresh_claims)?;

        // Store refresh token hash in database
        let token_hash = hash_token(&refresh_token);
        let expires_at = Utc::now()
            + Duration::seconds(self.auth_provider.refresh_token_ttl_secs() as i64);
        let stored_token = RefreshToken::new(token_hash, user.id, expires_at);

        self.refresh_token_repo
            .create(&stored_token)
            .await
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            expires_in: access_token_ttl,
        })
    }
}

/// Hashes a token value using SHA256.
fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}
