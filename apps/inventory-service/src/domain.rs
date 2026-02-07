//! Domain layer containing core business logic and entities.
//!
//! This module defines the domain models, value objects, and business rules
//! for the inventory management service.
//!
//! # Structure
//! - `error`: Domain error types
//! - `idempotency`: Operation idempotency entities and value objects
//! - `inventory`: Inventory item entities and value objects (SkuId, Quantity)
//! - `ledger`: Audit ledger entry entities

mod error;
mod idempotency;
mod inventory;
mod ledger;

// Re-export public API
pub use error::DomainError;
pub use idempotency::{IdempotencyRecord, OperationId, OperationStatus, OperationType};
pub use inventory::{InventoryItem, Quantity, SkuId};
pub use ledger::LedgerEntry;
