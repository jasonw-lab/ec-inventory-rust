//! Idempotency domain models: OperationId, OperationType, and IdempotencyRecord.

use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use super::error::DomainError;
use super::inventory::SkuId;

/// Regex pattern for valid operation ID format: [A-Za-z0-9-]{1,128}
static OPERATION_ID_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9-]{1,128}$").unwrap());

/// Operation ID value object.
///
/// Represents a unique identifier for an operation, used for idempotency control.
/// Valid format: 1-128 characters, alphanumeric and hyphens only [A-Za-z0-9-].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OperationId(String);

impl OperationId {
    /// Minimum length for operation ID
    pub const MIN_LENGTH: usize = 1;
    /// Maximum length for operation ID
    pub const MAX_LENGTH: usize = 128;

    /// Creates a new OperationId after validation.
    ///
    /// # Errors
    /// Returns `DomainError::InvalidOperationId` if the format is invalid.
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();

        if value.is_empty() {
            return Err(DomainError::InvalidOperationId(
                "operation ID cannot be empty".to_string(),
            ));
        }

        if value.len() > Self::MAX_LENGTH {
            return Err(DomainError::InvalidOperationId(format!(
                "operation ID exceeds maximum length of {} characters",
                Self::MAX_LENGTH
            )));
        }

        if !OPERATION_ID_REGEX.is_match(&value) {
            return Err(DomainError::InvalidOperationId(
                "operation ID must contain only alphanumeric characters and hyphens".to_string(),
            ));
        }

        Ok(Self(value))
    }

    /// Returns the inner string value.
    #[inline]
    pub fn value(&self) -> &str {
        &self.0
    }

    /// Consumes self and returns the inner String.
    #[inline]
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl TryFrom<String> for OperationId {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<&str> for OperationId {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl AsRef<str> for OperationId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for OperationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Operation type enum.
///
/// Represents the type of inventory operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperationType {
    /// Decrease inventory (sales, reservations)
    Decrease,
    /// Compensate a previous decrease (cancellations, returns)
    Compensate,
    /// Initial data load
    InitialLoad,
    /// Manual adjustment by admin
    Adjustment,
}

impl OperationType {
    /// Returns the string representation of the operation type.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Decrease => "DECREASE",
            Self::Compensate => "COMPENSATE",
            Self::InitialLoad => "INITIAL_LOAD",
            Self::Adjustment => "ADJUSTMENT",
        }
    }
}

impl std::fmt::Display for OperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TryFrom<&str> for OperationType {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_uppercase().as_str() {
            "DECREASE" => Ok(Self::Decrease),
            "COMPENSATE" => Ok(Self::Compensate),
            "INITIAL_LOAD" => Ok(Self::InitialLoad),
            "ADJUSTMENT" => Ok(Self::Adjustment),
            _ => Err(DomainError::InvalidOperationType {
                expected: "DECREASE, COMPENSATE, INITIAL_LOAD, or ADJUSTMENT".to_string(),
                actual: value.to_string(),
            }),
        }
    }
}

/// Operation status enum.
///
/// Represents the result status of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperationStatus {
    /// Operation was successfully applied
    Applied,
    /// Operation failed
    Failed,
    /// Operation was skipped (duplicate)
    Skipped,
}

impl OperationStatus {
    /// Returns the string representation of the status.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Applied => "APPLIED",
            Self::Skipped => "SKIPPED",
            Self::Failed => "FAILED",
        }
    }
}

impl std::fmt::Display for OperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Idempotency record entity.
///
/// Records an operation for idempotency checking and replay prevention.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdempotencyRecord {
    /// Unique operation identifier
    pub operation_id: OperationId,
    /// Target SKU for this operation
    pub sku_id: SkuId,
    /// Type of operation performed
    pub operation_type: OperationType,
    /// Quantity involved in the operation
    pub quantity: i32,
    /// For COMPENSATE: the original operation being compensated
    pub target_operation_id: Option<OperationId>,
    /// Result status of the operation
    pub status: OperationStatus,
    /// Error code if the operation failed
    pub error_code: Option<String>,
    /// Error message if the operation failed
    pub error_message: Option<String>,
    /// Number of times this operation ID has been seen
    pub seen_count: u64,
    /// Timestamp when this record was first created
    pub created_at: DateTime<Utc>,
    /// Timestamp when this record was last seen
    pub last_seen_at: DateTime<Utc>,
}

impl IdempotencyRecord {
    /// Creates a new successful idempotency record.
    pub fn new_applied(
        operation_id: OperationId,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<OperationId>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            operation_id,
            sku_id,
            operation_type,
            quantity,
            target_operation_id,
            status: OperationStatus::Applied,
            error_code: None,
            error_message: None,
            seen_count: 1,
            created_at: now,
            last_seen_at: now,
        }
    }

    /// Creates a new failed idempotency record.
    pub fn new_failed(
        operation_id: OperationId,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<OperationId>,
        error_code: String,
        error_message: String,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            operation_id,
            sku_id,
            operation_type,
            quantity,
            target_operation_id,
            status: OperationStatus::Failed,
            error_code: Some(error_code),
            error_message: Some(error_message),
            seen_count: 1,
            created_at: now,
            last_seen_at: now,
        }
    }

    /// Creates a new skipped idempotency record.
    pub fn new_skipped(
        operation_id: OperationId,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<OperationId>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            operation_id,
            sku_id,
            operation_type,
            quantity,
            target_operation_id,
            status: OperationStatus::Skipped,
            error_code: None,
            error_message: None,
            seen_count: 1,
            created_at: now,
            last_seen_at: now,
        }
    }

    /// Checks if this record conflicts with the given parameters.
    ///
    /// A conflict occurs when the same operation_id is used with different parameters.
    pub fn conflicts_with(
        &self,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<&OperationId>,
    ) -> bool {
        self.sku_id != sku_id
            || self.operation_type != operation_type
            || self.quantity != quantity
            || self.target_operation_id.as_ref() != target_operation_id
    }

    /// Increments the seen count and updates last_seen_at.
    pub fn record_duplicate_access(&mut self, now: DateTime<Utc>) {
        self.seen_count += 1;
        self.last_seen_at = now;
    }

    /// Returns true if this operation was successful.
    #[inline]
    pub fn is_applied(&self) -> bool {
        self.status == OperationStatus::Applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod operation_id {
        use super::*;

        #[test]
        fn valid_operation_id() {
            assert!(OperationId::new("order-12345").is_ok());
            assert!(OperationId::new("ABC123").is_ok());
            assert!(OperationId::new("a").is_ok());
            assert!(OperationId::new("a".repeat(128)).is_ok());
        }

        #[test]
        fn invalid_operation_id_empty() {
            let result = OperationId::new("");
            assert!(matches!(result, Err(DomainError::InvalidOperationId(_))));
        }

        #[test]
        fn invalid_operation_id_too_long() {
            let result = OperationId::new("a".repeat(129));
            assert!(matches!(result, Err(DomainError::InvalidOperationId(_))));
        }

        #[test]
        fn invalid_operation_id_special_chars() {
            assert!(OperationId::new("order_123").is_err()); // underscore
            assert!(OperationId::new("order.123").is_err()); // dot
            assert!(OperationId::new("order 123").is_err()); // space
            assert!(OperationId::new("order@123").is_err()); // at sign
        }

        #[test]
        fn operation_id_display() {
            let op_id = OperationId::new("order-12345").unwrap();
            assert_eq!(format!("{}", op_id), "order-12345");
        }
    }

    mod operation_type {
        use super::*;

        #[test]
        fn from_str_valid() {
            assert_eq!(
                OperationType::try_from("DECREASE").unwrap(),
                OperationType::Decrease
            );
            assert_eq!(
                OperationType::try_from("compensate").unwrap(),
                OperationType::Compensate
            );
            assert_eq!(
                OperationType::try_from("INITIAL_LOAD").unwrap(),
                OperationType::InitialLoad
            );
            assert_eq!(
                OperationType::try_from("Adjustment").unwrap(),
                OperationType::Adjustment
            );
        }

        #[test]
        fn from_str_invalid() {
            let result = OperationType::try_from("UNKNOWN");
            assert!(matches!(
                result,
                Err(DomainError::InvalidOperationType { .. })
            ));
        }

        #[test]
        fn as_str() {
            assert_eq!(OperationType::Decrease.as_str(), "DECREASE");
            assert_eq!(OperationType::Compensate.as_str(), "COMPENSATE");
            assert_eq!(OperationType::InitialLoad.as_str(), "INITIAL_LOAD");
            assert_eq!(OperationType::Adjustment.as_str(), "ADJUSTMENT");
        }
    }

    mod idempotency_record {
        use super::*;

        fn create_record() -> IdempotencyRecord {
            IdempotencyRecord::new_applied(
                OperationId::new("op-123").unwrap(),
                SkuId::new(1).unwrap(),
                OperationType::Decrease,
                10,
                None,
                Utc::now(),
            )
        }

        #[test]
        fn conflicts_with_different_sku() {
            let record = create_record();
            assert!(record.conflicts_with(
                SkuId::new(2).unwrap(),
                OperationType::Decrease,
                10,
                None
            ));
        }

        #[test]
        fn conflicts_with_different_type() {
            let record = create_record();
            assert!(record.conflicts_with(
                SkuId::new(1).unwrap(),
                OperationType::Compensate,
                10,
                None
            ));
        }

        #[test]
        fn conflicts_with_different_quantity() {
            let record = create_record();
            assert!(record.conflicts_with(
                SkuId::new(1).unwrap(),
                OperationType::Decrease,
                20,
                None
            ));
        }

        #[test]
        fn no_conflict_with_same_params() {
            let record = create_record();
            assert!(!record.conflicts_with(
                SkuId::new(1).unwrap(),
                OperationType::Decrease,
                10,
                None
            ));
        }

        #[test]
        fn record_duplicate_access() {
            let mut record = create_record();
            let old_count = record.seen_count;
            let old_last_seen = record.last_seen_at;

            std::thread::sleep(std::time::Duration::from_millis(10));
            record.record_duplicate_access(Utc::now());

            assert_eq!(record.seen_count, old_count + 1);
            assert!(record.last_seen_at > old_last_seen);
        }
    }
}
