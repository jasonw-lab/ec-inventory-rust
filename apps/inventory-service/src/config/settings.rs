use config::{Config, ConfigError, Environment};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub server: ServerSettings,
    pub database: DatabaseSettings,
    pub logging: LoggingSettings,
    pub idempotency: IdempotencySettings,
    pub jwt: JwtSettings,
    pub redis: RedisSettings,
    pub auth: AuthSettings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseSettings {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout: u64,
    pub idle_timeout: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingSettings {
    pub level: String,
    pub format: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct IdempotencySettings {
    pub ttl_days: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct JwtSettings {
    /// Path to RSA private key (PEM format)
    pub private_key_path: String,
    /// Path to RSA public key (PEM format)
    pub public_key_path: String,
    /// Key ID for JWT header (kid)
    pub key_id: String,
    /// Access token expiration in seconds (default: 15 minutes)
    #[serde(default = "default_access_token_ttl")]
    pub access_token_ttl_secs: u64,
    /// Refresh token expiration in seconds (default: 7 days)
    #[serde(default = "default_refresh_token_ttl")]
    pub refresh_token_ttl_secs: u64,
}

fn default_access_token_ttl() -> u64 {
    1800 // 30 minutes (ADR-009)
}

fn default_refresh_token_ttl() -> u64 {
    604800 // 7 days
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisSettings {
    /// Redis connection URL
    pub url: String,
    /// Redis password (optional)
    pub password: Option<String>,
    /// Connection pool size (default: 10)
    #[serde(default = "default_redis_pool_size")]
    pub pool_size: u32,
    /// Connection timeout in seconds (default: 5)
    #[serde(default = "default_redis_timeout")]
    pub connect_timeout_secs: u64,
}

fn default_redis_pool_size() -> u32 {
    10
}

fn default_redis_timeout() -> u64 {
    5
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthSettings {
    /// Initial admin username
    pub admin_username: Option<String>,
    /// Initial admin password (only used at first startup)
    pub admin_password: Option<String>,
    /// Rate limit: max login attempts per minute
    #[serde(default = "default_rate_limit")]
    pub rate_limit_per_minute: u32,
    /// Token blacklist TTL in seconds (should match access_token_ttl_secs)
    #[serde(default = "default_blacklist_ttl")]
    pub blacklist_ttl_secs: u64,
}

fn default_rate_limit() -> u32 {
    5 // 5 attempts per minute (ADR-009)
}

fn default_blacklist_ttl() -> u64 {
    1800 // 30 minutes (same as access token, ADR-009)
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let config = Config::builder()
            .set_default("server.host", "0.0.0.0")?
            .set_default("server.port", 8080)?
            .set_default("database.max_connections", 10)?
            .set_default("database.min_connections", 2)?
            .set_default("database.connect_timeout", 30)?
            .set_default("database.idle_timeout", 600)?
            .set_default("logging.level", "info")?
            .set_default("logging.format", "json")?
            .set_default("idempotency.ttl_days", 7)?
            // JWT defaults
            .set_default("jwt.private_key_path", "./keys/private.pem")?
            .set_default("jwt.public_key_path", "./keys/public.pem")?
            .set_default("jwt.key_id", "inventory-service-key-001")?
            .set_default("jwt.access_token_ttl_secs", 900)?
            .set_default("jwt.refresh_token_ttl_secs", 604800)?
            // Redis defaults
            .set_default("redis.url", "redis://127.0.0.1:6379/0")?
            .set_default("redis.pool_size", 10)?
            .set_default("redis.connect_timeout_secs", 5)?
            // Auth defaults
            .set_default("auth.rate_limit_per_minute", 10)?
            .set_default("auth.blacklist_ttl_secs", 900)?
            .add_source(Environment::default().separator("__"))
            .build()?;

        config.try_deserialize()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.database.url.is_empty() {
            return Err("DATABASE__URL must be set".to_string());
        }

        if self.server.port == 0 {
            return Err("SERVER__PORT must be greater than 0".to_string());
        }

        if self.idempotency.ttl_days == 0 {
            return Err("IDEMPOTENCY__TTL_DAYS must be greater than 0".to_string());
        }

        if self.jwt.private_key_path.is_empty() {
            return Err("JWT__PRIVATE_KEY_PATH must be set".to_string());
        }

        if self.jwt.public_key_path.is_empty() {
            return Err("JWT__PUBLIC_KEY_PATH must be set".to_string());
        }

        if self.redis.url.is_empty() {
            return Err("REDIS__URL must be set".to_string());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_default() {
        std::env::set_var("DATABASE__URL", "mysql://localhost/test");
        let settings = Settings::new().unwrap();
        assert_eq!(settings.server.host, "0.0.0.0");
        assert_eq!(settings.server.port, 8080);
        assert_eq!(settings.idempotency.ttl_days, 7);
    }
}
