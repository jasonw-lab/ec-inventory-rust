//! Service layer error types.

use thiserror::Error;

use crate::domain::DomainError;
use crate::repository::RepositoryError;

/// Service-level errors.
#[derive(Debug, Error)]
pub enum ServiceError {
    /// Domain validation error
    #[error("validation error: {0}")]
    Validation(String),

    /// SKU not found
    #[error("SKU not found: {0}")]
    SkuNotFound(u64),

    /// Insufficient stock for the operation
    #[error("insufficient stock: available={available}, requested={requested}")]
    InsufficientStock { available: i32, requested: i32 },

    /// Excessive compensation attempt
    #[error("excessive compensation: original={original}, attempted={attempted}")]
    ExcessiveCompensation { original: i32, attempted: i32 },

    /// Quantity overflow
    #[error("quantity overflow: current={current}, change={change}")]
    QuantityOverflow { current: i32, change: i32 },

    /// Duplicate operation (idempotent replay - not an error, but signals skip)
    #[error("duplicate operation: {0}")]
    DuplicateOperation(String),

    /// Operation ID conflict (same ID with different parameters)
    #[error("operation ID conflict: {0}")]
    OperationIdConflict(String),

    /// Target operation not found (for compensation)
    #[error("target operation not found: {0}")]
    TargetOperationNotFound(String),

    /// Invalid operation type
    #[error("invalid operation type: expected {expected}, got {actual}")]
    InvalidOperationType { expected: String, actual: String },

    /// Concurrency conflict (optimistic lock failure)
    #[error("concurrency conflict: {0}")]
    ConcurrencyConflict(String),

    /// Database error
    #[error("database error: {0}")]
    Database(String),

    /// Internal error
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<DomainError> for ServiceError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::InvalidSkuId(msg) => ServiceError::Validation(msg),
            DomainError::InvalidQuantity(msg) => ServiceError::Validation(msg),
            DomainError::InvalidOperationId(msg) => ServiceError::Validation(msg),
            DomainError::SkuNotFound(sku_id) => ServiceError::SkuNotFound(sku_id),
            DomainError::InsufficientStock {
                available,
                requested,
            } => ServiceError::InsufficientStock {
                available,
                requested,
            },
            DomainError::ExcessiveCompensation { original, attempted } => {
                ServiceError::ExcessiveCompensation { original, attempted }
            }
            DomainError::QuantityOverflow { current, change } => {
                ServiceError::QuantityOverflow { current, change }
            }
            DomainError::DuplicateOperation(op_id) => ServiceError::DuplicateOperation(op_id),
            DomainError::OperationIdConflict { operation_id } => {
                ServiceError::OperationIdConflict(operation_id)
            }
            DomainError::TargetOperationNotFound(op_id) => {
                ServiceError::TargetOperationNotFound(op_id)
            }
            DomainError::InvalidOperationType { expected, actual } => {
                ServiceError::InvalidOperationType { expected, actual }
            }
        }
    }
}

impl From<RepositoryError> for ServiceError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::Database(db_err) => ServiceError::Database(db_err.to_string()),
            RepositoryError::NotFound(msg) => ServiceError::Internal(format!("not found: {}", msg)),
            RepositoryError::Domain(domain_err) => domain_err.into(),
            RepositoryError::ConcurrencyConflict(msg) => ServiceError::Internal(msg),
            RepositoryError::DataIntegrity(msg) => {
                ServiceError::Internal(format!("data integrity error: {}", msg))
            }
        }
    }
}

/// Result of a successful decrease operation.
#[derive(Debug, Clone)]
pub struct DecreaseResult {
    /// The operation ID
    pub operation_id: String,
    /// The SKU ID
    pub sku_id: u64,
    /// Whether this was a new operation or a replay
    pub is_replay: bool,
    /// Current quantity after the operation
    pub current_quantity: i32,
    /// Timestamp of the operation
    pub processed_at: chrono::DateTime<chrono::Utc>,
}

/// Result of a successful compensate operation.
#[derive(Debug, Clone)]
pub struct CompensateResult {
    /// The operation ID
    pub operation_id: String,
    /// The target operation ID being compensated
    pub target_operation_id: String,
    /// The SKU ID
    pub sku_id: u64,
    /// Whether this was a new operation or a replay
    pub is_replay: bool,
    /// Current quantity after the operation
    pub current_quantity: i32,
    /// Timestamp of the operation
    pub processed_at: chrono::DateTime<chrono::Utc>,
}

/// Result of inventory query.
#[derive(Debug, Clone)]
pub struct InventoryResult {
    /// The SKU ID
    pub sku_id: u64,
    /// Current quantity
    pub quantity: i32,
    /// Last updated timestamp
    pub last_updated_at: chrono::DateTime<chrono::Utc>,
}

/// Result of inventory detail query (admin).
#[derive(Debug, Clone)]
pub struct InventoryDetailResult {
    /// The SKU ID
    pub sku_id: u64,
    /// Current quantity
    pub quantity: i32,
    /// Created timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Last updated timestamp
    pub last_updated_at: chrono::DateTime<chrono::Utc>,
}

/// Result of inventory adjustment operation (admin).
#[derive(Debug, Clone)]
pub struct AdjustmentResult {
    /// The operation ID
    pub operation_id: String,
    /// The SKU ID
    pub sku_id: u64,
    /// Whether this was a replay
    pub is_replay: bool,
    /// Quantity before adjustment
    pub before_quantity: i32,
    /// Quantity after adjustment
    pub after_quantity: i32,
    /// Timestamp of adjustment
    pub adjusted_at: chrono::DateTime<chrono::Utc>,
}
