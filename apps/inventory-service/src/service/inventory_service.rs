//! Inventory service implementation.

use std::sync::Arc;

use chrono::Utc;
use sea_orm::{DatabaseConnection, TransactionTrait};
use tracing::{info, instrument};

use crate::domain::{
    IdempotencyRecord, InventoryItem, LedgerEntry, OperationId, OperationType, Quantity, SkuId,
};
use crate::repository::{
    IdempotencyRepository, InventoryRepository, LedgerRepository,
};

use super::error::{AdjustmentResult, CompensateResult, DecreaseResult, InventoryDetailResult, InventoryResult, ServiceError};

/// Inventory service for managing stock operations.
pub struct InventoryService<I, D, L>
where
    I: InventoryRepository,
    D: IdempotencyRepository,
    L: LedgerRepository,
{
    db: DatabaseConnection,
    inventory_repo: Arc<I>,
    idempotency_repo: Arc<D>,
    ledger_repo: Arc<L>,
}

impl<I, D, L> InventoryService<I, D, L>
where
    I: InventoryRepository,
    D: IdempotencyRepository,
    L: LedgerRepository,
{
    /// Creates a new inventory service.
    pub fn new(
        db: DatabaseConnection,
        inventory_repo: Arc<I>,
        idempotency_repo: Arc<D>,
        ledger_repo: Arc<L>,
    ) -> Self {
        Self {
            db,
            inventory_repo,
            idempotency_repo,
            ledger_repo,
        }
    }

    /// Decreases inventory for a given SKU.
    ///
    /// This operation is idempotent: if the same operation_id is sent again
    /// with the same parameters, the previous result is returned without
    /// performing the operation again.
    #[instrument(skip(self), fields(operation_id = %operation_id, sku_id = %sku_id, quantity = quantity))]
    pub async fn decrease(
        &self,
        operation_id: OperationId,
        sku_id: SkuId,
        quantity: i32,
    ) -> Result<DecreaseResult, ServiceError> {
        if quantity <= 0 {
            return Err(ServiceError::Validation(
                "quantity must be positive".to_string(),
            ));
        }

        let now = Utc::now();

        // Start transaction with REPEATABLE READ isolation
        let txn = self.db.begin().await.map_err(|e| {
            ServiceError::Database(format!("failed to start transaction: {}", e))
        })?;

        // Check idempotency
        if let Some(existing) = self.idempotency_repo.find_by_id(&txn, &operation_id).await? {
            // Check for conflict (same ID, different parameters)
            if existing.conflicts_with(sku_id, OperationType::Decrease, quantity, None) {
                txn.rollback().await.ok();
                return Err(ServiceError::OperationIdConflict(
                    operation_id.value().to_string(),
                ));
            }

            // Idempotent replay
            txn.rollback().await.ok();
            info!("idempotent replay detected");

            // Get current inventory for response
            let item = self.inventory_repo.find_by_id(sku_id).await?;
            let current_quantity = item.map(|i| i.quantity.value()).unwrap_or(0);

            return Ok(DecreaseResult {
                operation_id: operation_id.value().to_string(),
                sku_id: sku_id.value(),
                is_replay: true,
                current_quantity,
                processed_at: existing.created_at,
            });
        }

        // Acquire pessimistic lock and get current inventory
        let mut item = self
            .inventory_repo
            .find_for_update(&txn, sku_id)
            .await?
            .ok_or(ServiceError::SkuNotFound(sku_id.value()))?;

        // Check stock sufficiency
        let before_quantity = item.quantity.value();
        if before_quantity < quantity {
            // Record failed operation for idempotency
            let failed_record = IdempotencyRecord::new_failed(
                operation_id.clone(),
                sku_id,
                OperationType::Decrease,
                quantity,
                None,
                "INSUFFICIENT_STOCK".to_string(),
                format!("available={}, requested={}", before_quantity, quantity),
                now,
            );
            self.idempotency_repo.insert(&txn, &failed_record).await?;
            txn.commit().await.map_err(|e| {
                ServiceError::Database(format!("failed to commit transaction: {}", e))
            })?;

            return Err(ServiceError::InsufficientStock {
                available: before_quantity,
                requested: quantity,
            });
        }

        // Decrease inventory
        item.decrease(quantity, now)?;
        self.inventory_repo.update(&txn, &item).await?;

        let after_quantity = item.quantity.value();

        // Record successful operation
        let record = IdempotencyRecord::new_applied(
            operation_id.clone(),
            sku_id,
            OperationType::Decrease,
            quantity,
            None,
            now,
        );
        self.idempotency_repo.insert(&txn, &record).await?;

        // Record audit log
        let ledger_entry = LedgerEntry::new_decrease(
            operation_id.clone(),
            sku_id,
            quantity,
            before_quantity,
            after_quantity,
            now,
        );
        self.ledger_repo.insert(&txn, &ledger_entry).await?;

        // Commit transaction
        txn.commit().await.map_err(|e| {
            ServiceError::Database(format!("failed to commit transaction: {}", e))
        })?;

        info!(before = before_quantity, after = after_quantity, "inventory decreased");

        Ok(DecreaseResult {
            operation_id: operation_id.value().to_string(),
            sku_id: sku_id.value(),
            is_replay: false,
            current_quantity: after_quantity,
            processed_at: now,
        })
    }

    /// Compensates a previous decrease operation.
    ///
    /// This restores inventory that was previously decreased.
    /// The operation is idempotent.
    #[instrument(skip(self), fields(operation_id = %operation_id, target_operation_id = %target_operation_id, sku_id = %sku_id, quantity = quantity))]
    pub async fn compensate(
        &self,
        operation_id: OperationId,
        target_operation_id: OperationId,
        sku_id: SkuId,
        quantity: i32,
    ) -> Result<CompensateResult, ServiceError> {
        if quantity <= 0 {
            return Err(ServiceError::Validation(
                "quantity must be positive".to_string(),
            ));
        }

        let now = Utc::now();

        // Start transaction
        let txn = self.db.begin().await.map_err(|e| {
            ServiceError::Database(format!("failed to start transaction: {}", e))
        })?;

        // Check idempotency
        if let Some(existing) = self.idempotency_repo.find_by_id(&txn, &operation_id).await? {
            // Check for conflict
            if existing.conflicts_with(
                sku_id,
                OperationType::Compensate,
                quantity,
                Some(&target_operation_id),
            ) {
                txn.rollback().await.ok();
                return Err(ServiceError::OperationIdConflict(
                    operation_id.value().to_string(),
                ));
            }

            // Idempotent replay
            txn.rollback().await.ok();
            info!("idempotent replay detected");

            let item = self.inventory_repo.find_by_id(sku_id).await?;
            let current_quantity = item.map(|i| i.quantity.value()).unwrap_or(0);

            return Ok(CompensateResult {
                operation_id: operation_id.value().to_string(),
                target_operation_id: target_operation_id.value().to_string(),
                sku_id: sku_id.value(),
                is_replay: true,
                current_quantity,
                processed_at: existing.created_at,
            });
        }

        // Verify target operation exists and is a DECREASE
        let target_record = self
            .idempotency_repo
            .find_by_id(&txn, &target_operation_id)
            .await?
            .ok_or_else(|| {
                ServiceError::TargetOperationNotFound(target_operation_id.value().to_string())
            })?;

        if target_record.operation_type != OperationType::Decrease {
            txn.rollback().await.ok();
            return Err(ServiceError::InvalidOperationType {
                expected: "DECREASE".to_string(),
                actual: target_record.operation_type.as_str().to_string(),
            });
        }

        // Check for excessive compensation
        if quantity > target_record.quantity {
            txn.rollback().await.ok();
            return Err(ServiceError::ExcessiveCompensation {
                original: target_record.quantity,
                attempted: quantity,
            });
        }

        // Acquire pessimistic lock
        let mut item = self
            .inventory_repo
            .find_for_update(&txn, sku_id)
            .await?
            .ok_or(ServiceError::SkuNotFound(sku_id.value()))?;

        let before_quantity = item.quantity.value();

        // Check for overflow
        if let Err(e) = item.increase(quantity, now) {
            txn.rollback().await.ok();
            return Err(e.into());
        }

        self.inventory_repo.update(&txn, &item).await?;

        let after_quantity = item.quantity.value();

        // Record successful operation
        let record = IdempotencyRecord::new_applied(
            operation_id.clone(),
            sku_id,
            OperationType::Compensate,
            quantity,
            Some(target_operation_id.clone()),
            now,
        );
        self.idempotency_repo.insert(&txn, &record).await?;

        // Record audit log
        let ledger_entry = LedgerEntry::new_compensate(
            operation_id.clone(),
            target_operation_id.clone(),
            sku_id,
            quantity,
            before_quantity,
            after_quantity,
            now,
        );
        self.ledger_repo.insert(&txn, &ledger_entry).await?;

        // Commit transaction
        txn.commit().await.map_err(|e| {
            ServiceError::Database(format!("failed to commit transaction: {}", e))
        })?;

        info!(before = before_quantity, after = after_quantity, "inventory compensated");

        Ok(CompensateResult {
            operation_id: operation_id.value().to_string(),
            target_operation_id: target_operation_id.value().to_string(),
            sku_id: sku_id.value(),
            is_replay: false,
            current_quantity: after_quantity,
            processed_at: now,
        })
    }

    /// Gets the current inventory for a SKU.
    #[instrument(skip(self), fields(sku_id = %sku_id))]
    pub async fn get_inventory(&self, sku_id: SkuId) -> Result<InventoryResult, ServiceError> {
        let item = self
            .inventory_repo
            .find_by_id(sku_id)
            .await?
            .ok_or(ServiceError::SkuNotFound(sku_id.value()))?;

        Ok(InventoryResult {
            sku_id: sku_id.value(),
            quantity: item.quantity.value(),
            last_updated_at: item.last_updated_at,
        })
    }

    /// Gets the full inventory item for admin display.
    #[instrument(skip(self), fields(sku_id = %sku_id))]
    pub async fn get_inventory_detail(&self, sku_id: SkuId) -> Result<InventoryDetailResult, ServiceError> {
        let item = self
            .inventory_repo
            .find_by_id(sku_id)
            .await?
            .ok_or(ServiceError::SkuNotFound(sku_id.value()))?;

        Ok(InventoryDetailResult {
            sku_id: sku_id.value(),
            quantity: item.quantity.value(),
            created_at: item.created_at,
            last_updated_at: item.last_updated_at,
        })
    }

    /// Adjusts inventory (increase or decrease) with reason.
    /// Used by admin for manual adjustments.
    #[instrument(skip(self), fields(operation_id = %operation_id, sku_id = %sku_id, change = change))]
    pub async fn adjust(
        &self,
        operation_id: OperationId,
        sku_id: SkuId,
        change: i32,
        reason: String,
        expected_last_updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<AdjustmentResult, ServiceError> {
        let now = Utc::now();

        // Start transaction
        let txn = self.db.begin().await.map_err(|e| {
            ServiceError::Database(format!("failed to start transaction: {}", e))
        })?;

        // Check idempotency
        if let Some(existing) = self.idempotency_repo.find_by_id(&txn, &operation_id).await? {
            if existing.conflicts_with(sku_id, OperationType::Adjustment, change.abs(), None) {
                txn.rollback().await.ok();
                return Err(ServiceError::OperationIdConflict(
                    operation_id.value().to_string(),
                ));
            }

            // Idempotent replay
            txn.rollback().await.ok();
            info!("idempotent replay detected");

            let item = self.inventory_repo.find_by_id(sku_id).await?;
            let current_quantity = item.map(|i| i.quantity.value()).unwrap_or(0);

            return Ok(AdjustmentResult {
                operation_id: operation_id.value().to_string(),
                sku_id: sku_id.value(),
                is_replay: true,
                before_quantity: current_quantity, // Note: We don't have the original before/after in replay
                after_quantity: current_quantity,
                adjusted_at: existing.created_at,
            });
        }

        // Acquire pessimistic lock
        let mut item = self
            .inventory_repo
            .find_for_update(&txn, sku_id)
            .await?
            .ok_or(ServiceError::SkuNotFound(sku_id.value()))?;

        // Optimistic lock check
        if item.last_updated_at != expected_last_updated_at {
            txn.rollback().await.ok();
            return Err(ServiceError::ConcurrencyConflict(
                "inventory has been modified by another operation".to_string(),
            ));
        }

        let before_quantity = item.quantity.value();

        // Apply adjustment
        if change > 0 {
            item.increase(change, now)?;
        } else if change < 0 {
            let abs_change = change.abs();
            if before_quantity < abs_change {
                // Record failed operation
                let failed_record = IdempotencyRecord::new_failed(
                    operation_id.clone(),
                    sku_id,
                    OperationType::Adjustment,
                    abs_change,
                    None,
                    "INSUFFICIENT_STOCK".to_string(),
                    format!("available={}, requested={}", before_quantity, abs_change),
                    now,
                );
                self.idempotency_repo.insert(&txn, &failed_record).await?;
                txn.commit().await.map_err(|e| {
                    ServiceError::Database(format!("failed to commit transaction: {}", e))
                })?;

                return Err(ServiceError::InsufficientStock {
                    available: before_quantity,
                    requested: abs_change,
                });
            }
            item.decrease(abs_change, now)?;
        }

        self.inventory_repo.update(&txn, &item).await?;

        let after_quantity = item.quantity.value();

        // Record successful operation
        let record = IdempotencyRecord::new_applied(
            operation_id.clone(),
            sku_id,
            OperationType::Adjustment,
            change.abs(),
            None,
            now,
        );
        self.idempotency_repo.insert(&txn, &record).await?;

        // Record audit log
        let ledger_entry = LedgerEntry::new_adjustment(
            operation_id.clone(),
            sku_id,
            change,
            before_quantity,
            after_quantity,
            reason,
            now,
        );
        self.ledger_repo.insert(&txn, &ledger_entry).await?;

        // Commit transaction
        txn.commit().await.map_err(|e| {
            ServiceError::Database(format!("failed to commit transaction: {}", e))
        })?;

        info!(before = before_quantity, after = after_quantity, change = change, "inventory adjusted");

        Ok(AdjustmentResult {
            operation_id: operation_id.value().to_string(),
            sku_id: sku_id.value(),
            is_replay: false,
            before_quantity,
            after_quantity,
            adjusted_at: now,
        })
    }

    /// Creates a new inventory item with initial quantity.
    /// Used for import operations when SKU doesn't exist.
    #[instrument(skip(self), fields(operation_id = %operation_id, sku_id = %sku_id, quantity = quantity))]
    pub async fn create_inventory(
        &self,
        operation_id: OperationId,
        sku_id: SkuId,
        quantity: i32,
        reason: String,
    ) -> Result<AdjustmentResult, ServiceError> {
        if quantity < 0 {
            return Err(ServiceError::Validation(
                "quantity must be non-negative".to_string(),
            ));
        }

        let now = Utc::now();

        // Start transaction
        let txn = self.db.begin().await.map_err(|e| {
            ServiceError::Database(format!("failed to start transaction: {}", e))
        })?;

        // Check idempotency
        if let Some(existing) = self.idempotency_repo.find_by_id(&txn, &operation_id).await? {
            if existing.conflicts_with(sku_id, OperationType::InitialLoad, quantity, None) {
                txn.rollback().await.ok();
                return Err(ServiceError::OperationIdConflict(
                    operation_id.value().to_string(),
                ));
            }

            // Idempotent replay
            txn.rollback().await.ok();
            info!("idempotent replay detected");

            return Ok(AdjustmentResult {
                operation_id: operation_id.value().to_string(),
                sku_id: sku_id.value(),
                is_replay: true,
                before_quantity: 0,
                after_quantity: quantity,
                adjusted_at: existing.created_at,
            });
        }

        // Check if SKU already exists
        if self.inventory_repo.find_for_update(&txn, sku_id).await?.is_some() {
            txn.rollback().await.ok();
            return Err(ServiceError::Validation(format!(
                "SKU {} already exists",
                sku_id.value()
            )));
        }

        // Create new inventory item
        let qty = Quantity::new(quantity)?;
        let item = InventoryItem::new(sku_id, qty, now, now);
        self.inventory_repo.create(&txn, &item).await?;

        // Record successful operation
        let record = IdempotencyRecord::new_applied(
            operation_id.clone(),
            sku_id,
            OperationType::InitialLoad,
            quantity,
            None,
            now,
        );
        self.idempotency_repo.insert(&txn, &record).await?;

        // Record audit log
        let ledger_entry = LedgerEntry::new_initial_load(
            operation_id.clone(),
            sku_id,
            quantity,
            reason,
            now,
        );
        self.ledger_repo.insert(&txn, &ledger_entry).await?;

        // Commit transaction
        txn.commit().await.map_err(|e| {
            ServiceError::Database(format!("failed to commit transaction: {}", e))
        })?;

        info!(quantity = quantity, "inventory created");

        Ok(AdjustmentResult {
            operation_id: operation_id.value().to_string(),
            sku_id: sku_id.value(),
            is_replay: false,
            before_quantity: 0,
            after_quantity: quantity,
            adjusted_at: now,
        })
    }
}
