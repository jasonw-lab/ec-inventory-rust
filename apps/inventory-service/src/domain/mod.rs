//! Domain layer containing core business logic and entities.
//!
//! This module defines the domain models, value objects, and business rules
//! for the inventory management service.

pub mod error;
pub mod idempotency;
pub mod inventory;
pub mod ledger;

// Re-export commonly used types
pub use error::DomainError;
pub use idempotency::{IdempotencyRecord, OperationId, OperationStatus, OperationType};
pub use inventory::{InventoryItem, Quantity, SkuId};
pub use ledger::LedgerEntry;
