//! Service layer containing business logic orchestration.
//!
//! This module implements the use cases for inventory management,
//! coordinating domain logic, repositories, and infrastructure.
//!
//! # Structure
//! - `error`: Service error types and result structs
//! - `inventory_service`: Core inventory operations (decrease, compensate, query)

mod error;
mod inventory_service;

// Re-export public API
pub use error::{AdjustmentResult, CompensateResult, DecreaseResult, InventoryDetailResult, InventoryResult, ServiceError};
pub use inventory_service::InventoryService;
