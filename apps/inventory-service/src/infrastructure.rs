//! Infrastructure layer for external dependencies.
//!
//! This module provides infrastructure concerns such as database connections,
//! tracing setup, and other cross-cutting concerns.
//!
//! # Structure
//! - `persistence`: Database connection and SeaORM entities
//! - `tracing`: Observability and logging setup

pub mod persistence;
mod tracing;

// Re-export public API
pub use persistence::database::create_connection_pool;
pub use self::tracing::init_tracing;
