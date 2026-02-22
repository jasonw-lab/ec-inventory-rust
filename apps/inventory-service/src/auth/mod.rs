//! Authentication module.
//!
//! This module provides authentication and authorization functionality.
//!
//! # Structure
//! - `provider`: AuthProvider trait for JWT operations
//! - `rs256_provider`: RS256 JWT implementation
//! - `password`: Password hashing with Argon2id
//! - `rate_limiter`: Rate limiting for login attempts
//! - `error`: Authentication error types

mod error;
mod password;
mod provider;
mod rate_limiter;
mod rs256_provider;

// Re-export public API
pub use error::AuthError;
pub use password::{hash_password, verify_password};
pub use provider::AuthProvider;
pub use rate_limiter::RateLimiter;
pub use rs256_provider::LocalRs256Provider;
