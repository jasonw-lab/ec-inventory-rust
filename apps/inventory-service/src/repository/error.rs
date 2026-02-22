//! Repository error types.

use thiserror::Error;

use crate::domain::DomainError;

/// Repository-level errors.
#[derive(Debug, Error)]
pub enum RepositoryError {
    /// Database error
    #[error("database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    /// Record not found
    #[error("record not found: {0}")]
    NotFound(String),

    /// Domain conversion error
    #[error("domain error: {0}")]
    Domain(#[from] DomainError),

    /// Concurrency conflict (optimistic lock failure)
    #[error("concurrency conflict: {0}")]
    ConcurrencyConflict(String),

    /// Data integrity error (unexpected/invalid data in database)
    #[error("data integrity error: {0}")]
    DataIntegrity(String),
}
