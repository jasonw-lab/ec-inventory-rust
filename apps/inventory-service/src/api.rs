//! API layer for HTTP endpoints.
//!
//! This module defines the REST API interface for the inventory service,
//! including routes, handlers, DTOs, and error handling.
//!
//! # Structure
//! - `routes`: Axum router configuration
//! - `handlers`: HTTP request handlers
//! - `dto`: Data Transfer Objects (request/response types)
//! - `error`: API error types and HTTP response mapping
//! - `middleware`: Custom middleware (logging, auth, etc.)

mod dto;
mod error;
mod handlers;
mod middleware;
mod routes;

// Re-export public API
pub use routes::{create_router, RouterDeps};
