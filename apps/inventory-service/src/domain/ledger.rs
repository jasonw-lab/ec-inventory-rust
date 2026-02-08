//! Ledger domain models: LedgerEntry for audit trail.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::idempotency::{OperationId, OperationType};
use super::inventory::SkuId;

/// Ledger entry entity.
///
/// Records a single inventory change for audit purposes.
/// Each entry captures the before/after state of an inventory operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LedgerEntry {
    /// Auto-generated ledger entry ID (None before persistence)
    pub id: Option<u64>,
    /// Operation that caused this change
    pub operation_id: OperationId,
    /// For COMPENSATE: the original operation being compensated
    pub target_operation_id: Option<OperationId>,
    /// SKU affected by this operation
    pub sku_id: SkuId,
    /// Type of operation performed
    pub operation_type: OperationType,
    /// Amount of change (negative for decrease, positive for increase)
    pub change_amount: i32,
    /// Quantity before the operation
    pub before_quantity: i32,
    /// Quantity after the operation
    pub after_quantity: i32,
    /// Reason for the change (used for ADJUSTMENT operations)
    pub reason: Option<String>,
    /// Timestamp when this entry was created
    pub created_at: DateTime<Utc>,
}

impl LedgerEntry {
    /// Creates a new ledger entry for a decrease operation.
    pub fn new_decrease(
        operation_id: OperationId,
        sku_id: SkuId,
        change_amount: i32,
        before_quantity: i32,
        after_quantity: i32,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: None,
            operation_id,
            target_operation_id: None,
            sku_id,
            operation_type: OperationType::Decrease,
            change_amount: -change_amount.abs(), // Ensure negative for decrease
            before_quantity,
            after_quantity,
            reason: None,
            created_at: now,
        }
    }

    /// Creates a new ledger entry for a compensate operation.
    pub fn new_compensate(
        operation_id: OperationId,
        target_operation_id: OperationId,
        sku_id: SkuId,
        change_amount: i32,
        before_quantity: i32,
        after_quantity: i32,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: None,
            operation_id,
            target_operation_id: Some(target_operation_id),
            sku_id,
            operation_type: OperationType::Compensate,
            change_amount: change_amount.abs(), // Ensure positive for compensate
            before_quantity,
            after_quantity,
            reason: None,
            created_at: now,
        }
    }

    /// Creates a new ledger entry for an initial load operation.
    pub fn new_initial_load(
        operation_id: OperationId,
        sku_id: SkuId,
        quantity: i32,
        reason: String,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: None,
            operation_id,
            target_operation_id: None,
            sku_id,
            operation_type: OperationType::InitialLoad,
            change_amount: quantity,
            before_quantity: 0,
            after_quantity: quantity,
            reason: Some(reason),
            created_at: now,
        }
    }

    /// Creates a new ledger entry for an adjustment operation.
    pub fn new_adjustment(
        operation_id: OperationId,
        sku_id: SkuId,
        change_amount: i32,
        before_quantity: i32,
        after_quantity: i32,
        reason: String,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: None,
            operation_id,
            target_operation_id: None,
            sku_id,
            operation_type: OperationType::Adjustment,
            change_amount,
            before_quantity,
            after_quantity,
            reason: Some(reason),
            created_at: now,
        }
    }

    /// Returns true if this is a decrease operation.
    #[inline]
    pub fn is_decrease(&self) -> bool {
        self.operation_type == OperationType::Decrease
    }

    /// Returns true if this is a compensate operation.
    #[inline]
    pub fn is_compensate(&self) -> bool {
        self.operation_type == OperationType::Compensate
    }

    /// Returns the absolute value of the change amount.
    #[inline]
    pub fn absolute_change(&self) -> i32 {
        self.change_amount.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_operation_id(s: &str) -> OperationId {
        OperationId::new(s).unwrap()
    }

    fn create_sku_id(v: u64) -> SkuId {
        SkuId::new(v).unwrap()
    }

    #[test]
    fn new_decrease_creates_negative_change() {
        let entry = LedgerEntry::new_decrease(
            create_operation_id("op-1"),
            create_sku_id(1),
            10,
            100,
            90,
            Utc::now(),
        );

        assert_eq!(entry.change_amount, -10);
        assert!(entry.is_decrease());
        assert!(!entry.is_compensate());
        assert_eq!(entry.absolute_change(), 10);
    }

    #[test]
    fn new_compensate_creates_positive_change() {
        let entry = LedgerEntry::new_compensate(
            create_operation_id("comp-1"),
            create_operation_id("op-1"),
            create_sku_id(1),
            10,
            90,
            100,
            Utc::now(),
        );

        assert_eq!(entry.change_amount, 10);
        assert!(entry.is_compensate());
        assert!(!entry.is_decrease());
        assert!(entry.target_operation_id.is_some());
    }

    #[test]
    fn new_initial_load() {
        let entry = LedgerEntry::new_initial_load(
            create_operation_id("init-1"),
            create_sku_id(1),
            500,
            "Initial import".to_string(),
            Utc::now(),
        );

        assert_eq!(entry.operation_type, OperationType::InitialLoad);
        assert_eq!(entry.before_quantity, 0);
        assert_eq!(entry.after_quantity, 500);
        assert_eq!(entry.change_amount, 500);
        assert_eq!(entry.reason, Some("Initial import".to_string()));
    }

    #[test]
    fn new_adjustment() {
        let entry = LedgerEntry::new_adjustment(
            create_operation_id("adj-1"),
            create_sku_id(1),
            -5,
            100,
            95,
            "Damaged goods".to_string(),
            Utc::now(),
        );

        assert_eq!(entry.operation_type, OperationType::Adjustment);
        assert_eq!(entry.reason, Some("Damaged goods".to_string()));
        assert_eq!(entry.change_amount, -5);
    }
}
