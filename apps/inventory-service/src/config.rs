//! Configuration management.
//!
//! This module handles application configuration loading and validation,
//! supporting environment variables and configuration files.
//!
//! # Structure
//! - `settings`: Configuration structs for various application components

mod settings;

// Re-export public API
pub use settings::{
    AuthSettings, DatabaseSettings, IdempotencySettings, JwtSettings, LoggingSettings,
    RedisSettings, ServerSettings, Settings,
};
