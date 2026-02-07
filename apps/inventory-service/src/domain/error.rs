//! Domain error types for the inventory service.

use thiserror::Error;

/// Domain-level errors that can occur during business logic execution.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum DomainError {
    /// SKU ID validation failed
    #[error("invalid SKU ID: {0}")]
    InvalidSkuId(String),

    /// Quantity validation failed
    #[error("invalid quantity: {0}")]
    InvalidQuantity(String),

    /// Operation ID validation failed
    #[error("invalid operation ID: {0}")]
    InvalidOperationId(String),

    /// SKU not found
    #[error("SKU not found: {0}")]
    SkuNotFound(u64),

    /// Insufficient stock for the requested operation
    #[error("insufficient stock: available={available}, requested={requested}")]
    InsufficientStock { available: i32, requested: i32 },

    /// Excessive compensation: attempting to compensate more than originally decreased
    #[error("excessive compensation: original={original}, attempted={attempted}")]
    ExcessiveCompensation { original: i32, attempted: i32 },

    /// Quantity overflow: operation would cause quantity to exceed maximum value
    #[error("quantity overflow: current={current}, change={change}")]
    QuantityOverflow { current: i32, change: i32 },

    /// Duplicate operation detected (idempotency)
    #[error("duplicate operation: {0}")]
    DuplicateOperation(String),

    /// Operation ID conflict: same ID with different parameters
    #[error("operation ID conflict: {operation_id} already used with different parameters")]
    OperationIdConflict { operation_id: String },

    /// Target operation not found (for compensation)
    #[error("target operation not found: {0}")]
    TargetOperationNotFound(String),

    /// Invalid operation type for the requested action
    #[error("invalid operation type: expected {expected}, got {actual}")]
    InvalidOperationType { expected: String, actual: String },
}
