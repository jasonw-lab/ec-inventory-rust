//! Redis connection pool and utilities.

use std::time::Duration;

use bb8::Pool;
use bb8_redis::RedisConnectionManager;

use crate::config::RedisSettings;

/// Type alias for Redis connection pool.
pub type RedisPool = Pool<RedisConnectionManager>;

/// Creates a Redis connection pool.
pub async fn create_redis_pool(settings: &RedisSettings) -> Result<RedisPool, RedisPoolError> {
    // Inject password into the URL if provided and not already present
    let url = build_redis_url(&settings.url, settings.password.as_deref());

    let manager = RedisConnectionManager::new(url.as_str())
        .map_err(|e| RedisPoolError::ConnectionFailed(e.to_string()))?;

    let pool = Pool::builder()
        .max_size(settings.pool_size)
        .connection_timeout(Duration::from_secs(settings.connect_timeout_secs))
        .build(manager)
        .await
        .map_err(|e| RedisPoolError::PoolCreationFailed(e.to_string()))?;

    // Test connection
    {
        let mut conn = pool
            .get()
            .await
            .map_err(|e| RedisPoolError::ConnectionFailed(e.to_string()))?;

        redis::cmd("PING")
            .query_async::<_, String>(&mut *conn)
            .await
            .map_err(|e| RedisPoolError::ConnectionFailed(e.to_string()))?;
    }

    tracing::info!("Redis connection pool created successfully");

    Ok(pool)
}

/// Redis pool error types.
#[derive(Debug, thiserror::Error)]
pub enum RedisPoolError {
    #[error("Failed to create Redis connection: {0}")]
    ConnectionFailed(String),

    #[error("Failed to create Redis pool: {0}")]
    PoolCreationFailed(String),
}

/// Build a Redis URL with optional password injection.
///
/// If `password` is `Some` and the URL has no existing userinfo, inserts
/// `:password@` after the scheme (e.g. `redis://:secret@host:port/db`).
fn build_redis_url(url: &str, password: Option<&str>) -> String {
    match password {
        None => url.to_string(),
        Some(pw) if pw.is_empty() => url.to_string(),
        Some(pw) => {
            // Only inject if there is no userinfo already in the URL.
            // redis://host  → redis://:pw@host
            // redis://user:pass@host → unchanged
            if let Some(rest) = url.strip_prefix("redis://") {
                if !rest.contains('@') {
                    return format!("redis://:{pw}@{rest}");
                }
            } else if let Some(rest) = url.strip_prefix("rediss://") {
                if !rest.contains('@') {
                    return format!("rediss://:{pw}@{rest}");
                }
            }
            url.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_redis_url_no_password() {
        let url = build_redis_url("redis://127.0.0.1:6379/0", None);
        assert_eq!(url, "redis://127.0.0.1:6379/0");
    }

    #[test]
    fn test_build_redis_url_with_password() {
        let url = build_redis_url("redis://192.168.1.199:6379/0", Some("secret"));
        assert_eq!(url, "redis://:secret@192.168.1.199:6379/0");
    }

    #[test]
    fn test_build_redis_url_already_has_auth() {
        let url = build_redis_url("redis://user:pass@127.0.0.1:6379/0", Some("other"));
        assert_eq!(url, "redis://user:pass@127.0.0.1:6379/0");
    }

    #[test]
    fn test_build_redis_url_rediss_scheme() {
        let url = build_redis_url("rediss://192.168.1.199:6380/0", Some("tls_pass"));
        assert_eq!(url, "rediss://:tls_pass@192.168.1.199:6380/0");
    }
}

