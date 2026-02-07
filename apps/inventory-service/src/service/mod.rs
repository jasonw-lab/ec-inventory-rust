//! Service layer containing business logic orchestration.
//!
//! This module implements the use cases for inventory management,
//! including decrease, compensate, and query operations.

pub mod error;
pub mod inventory_service;

pub use error::{CompensateResult, DecreaseResult, InventoryResult, ServiceError};
pub use inventory_service::InventoryService;
