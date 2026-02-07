//! SeaORM entities for database tables.
//!
//! This module defines the ORM entities that map to database tables.
//!
//! # Entities
//! - `inventory_items`: SKU inventory records
//! - `operation_idempotency`: Operation idempotency tracking
//! - `inventory_ledger`: Audit log entries
//! - `products`: Product master (Phase 1 standalone)

pub mod inventory_items;
pub mod inventory_ledger;
pub mod operation_idempotency;
pub mod products;

// Re-export entities for convenience
pub use inventory_items::Entity as InventoryItemsEntity;
pub use inventory_ledger::Entity as InventoryLedgerEntity;
pub use operation_idempotency::Entity as OperationIdempotencyEntity;
pub use products::Entity as ProductsEntity;
