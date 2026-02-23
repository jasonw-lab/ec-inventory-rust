//! RS256 JWT provider implementation.

use async_trait::async_trait;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use std::sync::Arc;

use crate::config::JwtSettings;
use crate::domain::{AuthClaims, TokenType, JWT_AUDIENCE, JWT_ISSUER};
use crate::infrastructure::RedisPool;

use super::error::AuthError;
use super::provider::AuthProvider;

/// Local RS256 JWT provider.
pub struct LocalRs256Provider {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    key_id: String,
    access_token_ttl_secs: u64,
    refresh_token_ttl_secs: u64,
    redis_pool: Option<Arc<RedisPool>>,
}

impl LocalRs256Provider {
    /// Creates a new RS256 provider from settings.
    pub fn new(settings: &JwtSettings, redis_pool: Option<Arc<RedisPool>>) -> Result<Self, AuthError> {
        let private_key = read_key_bytes(&settings.private_key_path, "private")?;

        let public_key = read_key_bytes(&settings.public_key_path, "public")?;

        let encoding_key = EncodingKey::from_rsa_pem(&private_key).map_err(|e| {
            AuthError::Internal(format!("Invalid private key format: {}", e))
        })?;

        let decoding_key = DecodingKey::from_rsa_pem(&public_key).map_err(|e| {
            AuthError::Internal(format!("Invalid public key format: {}", e))
        })?;

        Ok(Self {
            encoding_key,
            decoding_key,
            key_id: settings.key_id.clone(),
            access_token_ttl_secs: settings.access_token_ttl_secs,
            refresh_token_ttl_secs: settings.refresh_token_ttl_secs,
            redis_pool,
        })
    }

    fn create_header(&self) -> Header {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.key_id.clone());
        header
    }

    fn create_validation(&self) -> Validation {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.validate_exp = true;
        validation.set_issuer(&[JWT_ISSUER]);
        validation.set_audience(&[JWT_AUDIENCE]);
        validation
    }
}

fn read_key_bytes(path: &str, kind: &str) -> Result<Vec<u8>, AuthError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(original_error) => {
            let p = std::path::Path::new(path);
            if p.is_absolute() {
                return Err(AuthError::Internal(format!(
                    "Failed to read {kind} key from {path}: {original_error}"
                )));
            }

            let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let candidate = manifest_dir.join(p);
            match std::fs::read(&candidate) {
                Ok(bytes) => Ok(bytes),
                Err(fallback_error) => Err(AuthError::Internal(format!(
                    "Failed to read {kind} key from {path} (also tried {candidate:?}): {fallback_error}"
                ))),
            }
        }
    }
}

#[async_trait]
impl AuthProvider for LocalRs256Provider {
    fn generate_access_token(&self, claims: &AuthClaims) -> Result<String, AuthError> {
        encode(&self.create_header(), claims, &self.encoding_key)
            .map_err(|e| AuthError::Internal(format!("Failed to generate access token: {}", e)))
    }

    fn generate_refresh_token(&self, claims: &AuthClaims) -> Result<String, AuthError> {
        encode(&self.create_header(), claims, &self.encoding_key)
            .map_err(|e| AuthError::Internal(format!("Failed to generate refresh token: {}", e)))
    }

    fn validate_access_token(&self, token: &str) -> Result<AuthClaims, AuthError> {
        let token_data = decode::<AuthClaims>(token, &self.decoding_key, &self.create_validation())
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
                _ => AuthError::InvalidToken(e.to_string()),
            })?;

        let claims = token_data.claims;

        // Verify token type
        if claims.token_type != TokenType::Access {
            return Err(AuthError::InvalidToken("Expected access token".to_string()));
        }

        Ok(claims)
    }

    fn validate_refresh_token(&self, token: &str) -> Result<AuthClaims, AuthError> {
        let token_data = decode::<AuthClaims>(token, &self.decoding_key, &self.create_validation())
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
                _ => AuthError::InvalidToken(e.to_string()),
            })?;

        let claims = token_data.claims;

        // Verify token type
        if claims.token_type != TokenType::Refresh {
            return Err(AuthError::InvalidToken("Expected refresh token".to_string()));
        }

        Ok(claims)
    }

    async fn blacklist_token(&self, jti: &str, ttl_secs: u64) -> Result<(), AuthError> {
        let Some(pool) = &self.redis_pool else {
            // No Redis, skip blacklisting (fallback mode)
            tracing::warn!("Redis not available, skipping token blacklist");
            return Ok(());
        };

        let mut conn = pool.get().await.map_err(|e| {
            AuthError::Internal(format!("Failed to get Redis connection: {}", e))
        })?;

        let key = format!("blacklist:{}", jti);
        redis::cmd("SETEX")
            .arg(&key)
            .arg(ttl_secs)
            .arg("1")
            .query_async::<_, ()>(&mut *conn)
            .await
            .map_err(|e| AuthError::Internal(format!("Failed to blacklist token: {}", e)))?;

        Ok(())
    }

    async fn is_blacklisted(&self, jti: &str) -> Result<bool, AuthError> {
        let Some(pool) = &self.redis_pool else {
            // No Redis, assume not blacklisted (fallback mode)
            return Ok(false);
        };

        let mut conn = pool.get().await.map_err(|e| {
            AuthError::Internal(format!("Failed to get Redis connection: {}", e))
        })?;

        let key = format!("blacklist:{}", jti);
        let exists: i32 = redis::cmd("EXISTS")
            .arg(&key)
            .query_async::<_, i32>(&mut *conn)
            .await
            .map_err(|e| AuthError::Internal(format!("Failed to check blacklist: {}", e)))?;

        Ok(exists > 0)
    }

    fn access_token_ttl_secs(&self) -> u64 {
        self.access_token_ttl_secs
    }

    fn refresh_token_ttl_secs(&self) -> u64 {
        self.refresh_token_ttl_secs
    }
}
