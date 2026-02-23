//! Repository layer for data access.
//!
//! This module contains repository traits and their implementations
//! for accessing and manipulating data in the database.
//!
//! # Structure
//! - `traits`: Repository trait definitions (interfaces)
//! - `error`: Repository error types
//! - `inventory_repo`: Inventory repository implementation
//! - `idempotency_repo`: Idempotency repository implementation
//! - `ledger_repo`: Ledger repository implementation
//! - `user_repo`: User repository implementation
//! - `refresh_token_repo`: Refresh token repository implementation

mod error;
mod idempotency_repo;
mod inventory_repo;
mod ledger_repo;
mod refresh_token_repo;
mod traits;
mod user_repo;

// Re-export public API
pub use error::RepositoryError;
pub use idempotency_repo::IdempotencyRepositoryImpl;
pub use inventory_repo::InventoryRepositoryImpl;
pub use ledger_repo::LedgerRepositoryImpl;
pub use refresh_token_repo::{RefreshTokenRepository, RefreshTokenRepositoryImpl};
pub use traits::{
    HourlyStats, IdempotencyFilter, IdempotencyRepository, InventoryFilter, InventoryRepository,
    InventorySort, LedgerFilter, LedgerRepository, StockStatusFilter,
};
pub use user_repo::{UserListQuery, UserListResult, UserRepository, UserRepositoryImpl};
