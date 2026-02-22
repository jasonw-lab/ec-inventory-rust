//! Rate limiting for login attempts.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

use crate::infrastructure::RedisPool;

use super::error::AuthError;

/// Rate limiter for protecting against brute force attacks.
pub struct RateLimiter {
    redis_pool: Option<Arc<RedisPool>>,
    max_attempts: u32,
    window_secs: u64,
    // Fallback in-memory store when Redis is unavailable
    fallback_store: Arc<RwLock<HashMap<String, (u32, Instant)>>>,
}

impl RateLimiter {
    /// Creates a new rate limiter.
    pub fn new(redis_pool: Option<Arc<RedisPool>>, max_attempts: u32, window_secs: u64) -> Self {
        Self {
            redis_pool,
            max_attempts,
            window_secs,
            fallback_store: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Checks if a login attempt is allowed for the given key (e.g., username or IP).
    /// Returns Ok(()) if allowed, Err(AuthError::RateLimitExceeded) if not.
    pub async fn check_rate_limit(&self, key: &str) -> Result<(), AuthError> {
        let (count, ttl) = self.get_attempts(key).await?;

        if count >= self.max_attempts {
            return Err(AuthError::RateLimitExceeded {
                retry_after_secs: ttl,
            });
        }

        Ok(())
    }

    /// Records a failed login attempt.
    pub async fn record_failure(&self, key: &str) -> Result<(), AuthError> {
        self.increment_attempts(key).await
    }

    /// Clears the rate limit for a key (e.g., after successful login).
    pub async fn clear(&self, key: &str) -> Result<(), AuthError> {
        self.clear_attempts(key).await
    }

    async fn get_attempts(&self, key: &str) -> Result<(u32, u64), AuthError> {
        if let Some(pool) = &self.redis_pool {
            self.get_attempts_redis(pool, key).await
        } else {
            self.get_attempts_fallback(key).await
        }
    }

    async fn increment_attempts(&self, key: &str) -> Result<(), AuthError> {
        if let Some(pool) = &self.redis_pool {
            self.increment_attempts_redis(pool, key).await
        } else {
            self.increment_attempts_fallback(key).await
        }
    }

    async fn clear_attempts(&self, key: &str) -> Result<(), AuthError> {
        if let Some(pool) = &self.redis_pool {
            self.clear_attempts_redis(pool, key).await
        } else {
            self.clear_attempts_fallback(key).await
        }
    }

    // Redis implementations
    async fn get_attempts_redis(&self, pool: &RedisPool, key: &str) -> Result<(u32, u64), AuthError> {
        let mut conn = pool.get().await.map_err(|e| {
            tracing::warn!("Redis connection failed, falling back to memory: {}", e);
            AuthError::Internal(e.to_string())
        })?;

        let redis_key = format!("ratelimit:{}", key);

        let count: Option<u32> = redis::cmd("GET")
            .arg(&redis_key)
            .query_async::<_, Option<u32>>(&mut *conn)
            .await
            .unwrap_or(None);

        let ttl: i64 = redis::cmd("TTL")
            .arg(&redis_key)
            .query_async::<_, i64>(&mut *conn)
            .await
            .unwrap_or(-1);

        Ok((count.unwrap_or(0), ttl.max(0) as u64))
    }

    async fn increment_attempts_redis(&self, pool: &RedisPool, key: &str) -> Result<(), AuthError> {
        let mut conn = pool.get().await.map_err(|e| {
            AuthError::Internal(format!("Redis connection failed: {}", e))
        })?;

        let redis_key = format!("ratelimit:{}", key);

        // Use MULTI/EXEC for atomic increment with expiry
        redis::pipe()
            .atomic()
            .incr(&redis_key, 1)
            .expire(&redis_key, self.window_secs as i64)
            .query_async::<_, ()>(&mut *conn)
            .await
            .map_err(|e| AuthError::Internal(format!("Redis increment failed: {}", e)))?;

        Ok(())
    }

    async fn clear_attempts_redis(&self, pool: &RedisPool, key: &str) -> Result<(), AuthError> {
        let mut conn = pool.get().await.map_err(|e| {
            AuthError::Internal(format!("Redis connection failed: {}", e))
        })?;

        let redis_key = format!("ratelimit:{}", key);

        redis::cmd("DEL")
            .arg(&redis_key)
            .query_async::<_, ()>(&mut *conn)
            .await
            .map_err(|e| AuthError::Internal(format!("Redis delete failed: {}", e)))?;

        Ok(())
    }

    // Fallback in-memory implementations
    async fn get_attempts_fallback(&self, key: &str) -> Result<(u32, u64), AuthError> {
        let store = self.fallback_store.read().await;

        if let Some((count, start_time)) = store.get(key) {
            let elapsed = start_time.elapsed();
            let window = Duration::from_secs(self.window_secs);

            if elapsed < window {
                let remaining = (window - elapsed).as_secs();
                return Ok((*count, remaining));
            }
        }

        Ok((0, 0))
    }

    async fn increment_attempts_fallback(&self, key: &str) -> Result<(), AuthError> {
        let mut store = self.fallback_store.write().await;

        let now = Instant::now();
        let window = Duration::from_secs(self.window_secs);

        let entry = store.entry(key.to_string()).or_insert((0, now));

        // Reset if window has passed
        if entry.1.elapsed() >= window {
            *entry = (1, now);
        } else {
            entry.0 += 1;
        }

        Ok(())
    }

    async fn clear_attempts_fallback(&self, key: &str) -> Result<(), AuthError> {
        let mut store = self.fallback_store.write().await;
        store.remove(key);
        Ok(())
    }
}
