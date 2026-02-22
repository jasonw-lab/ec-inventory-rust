//! Infrastructure layer for external dependencies.
//!
//! This module provides infrastructure concerns such as database connections,
//! tracing setup, and other cross-cutting concerns.
//!
//! # Structure
//! - `persistence`: Database connection and SeaORM entities
//! - `tracing`: Observability and logging setup
//! - `redis`: Redis connection pool for caching and rate limiting

pub mod persistence;
pub mod redis;
mod tracing;

// Re-export public API
pub use persistence::database::create_connection_pool;
pub use redis::{create_redis_pool, RedisPool, RedisPoolError};
pub use self::tracing::init_tracing;
