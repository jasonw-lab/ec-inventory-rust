//! Repository layer for data access.
//!
//! This module contains repository traits and their implementations
//! for accessing and manipulating data in the database.

pub mod error;
pub mod idempotency_repo;
pub mod inventory_repo;
pub mod ledger_repo;
pub mod traits;

pub use error::RepositoryError;
pub use idempotency_repo::IdempotencyRepositoryImpl;
pub use inventory_repo::InventoryRepositoryImpl;
pub use ledger_repo::LedgerRepositoryImpl;
pub use traits::{IdempotencyRepository, InventoryRepository, LedgerRepository};
