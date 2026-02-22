//! Redis connection pool and utilities.

use std::time::Duration;

use bb8::Pool;
use bb8_redis::RedisConnectionManager;

use crate::config::RedisSettings;

/// Type alias for Redis connection pool.
pub type RedisPool = Pool<RedisConnectionManager>;

/// Creates a Redis connection pool.
pub async fn create_redis_pool(settings: &RedisSettings) -> Result<RedisPool, RedisPoolError> {
    let manager = RedisConnectionManager::new(settings.url.as_str())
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
