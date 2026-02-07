//! Repository trait definitions.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::DatabaseTransaction;

use crate::domain::{IdempotencyRecord, InventoryItem, LedgerEntry, OperationId, OperationType, SkuId};

use super::error::RepositoryError;

/// Repository for inventory items.
#[async_trait]
pub trait InventoryRepository: Send + Sync {
    /// Finds an inventory item by SKU ID with pessimistic lock (SELECT ... FOR UPDATE).
    async fn find_for_update(
        &self,
        txn: &DatabaseTransaction,
        sku_id: SkuId,
    ) -> Result<Option<InventoryItem>, RepositoryError>;

    /// Finds an inventory item by SKU ID (read-only).
    async fn find_by_id(&self, sku_id: SkuId) -> Result<Option<InventoryItem>, RepositoryError>;

    /// Updates an inventory item's quantity atomically.
    /// Returns the number of affected rows (0 if update condition not met).
    async fn update(
        &self,
        txn: &DatabaseTransaction,
        item: &InventoryItem,
    ) -> Result<u64, RepositoryError>;

    /// Creates a new inventory item.
    async fn create(
        &self,
        txn: &DatabaseTransaction,
        item: &InventoryItem,
    ) -> Result<(), RepositoryError>;
}

/// Repository for idempotency records.
#[async_trait]
pub trait IdempotencyRepository: Send + Sync {
    /// Finds an idempotency record by operation ID.
    async fn find_by_id(
        &self,
        txn: &DatabaseTransaction,
        operation_id: &OperationId,
    ) -> Result<Option<IdempotencyRecord>, RepositoryError>;

    /// Inserts a new idempotency record.
    async fn insert(
        &self,
        txn: &DatabaseTransaction,
        record: &IdempotencyRecord,
    ) -> Result<(), RepositoryError>;

    /// Checks if there's a conflict with existing record.
    /// Returns the existing record if found, None otherwise.
    async fn check_conflict(
        &self,
        txn: &DatabaseTransaction,
        operation_id: &OperationId,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<&OperationId>,
    ) -> Result<Option<IdempotencyRecord>, RepositoryError>;

    /// Deletes records older than the specified date (for TTL cleanup).
    async fn delete_before(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError>;
}

/// Repository for ledger entries.
#[async_trait]
pub trait LedgerRepository: Send + Sync {
    /// Inserts a new ledger entry.
    async fn insert(
        &self,
        txn: &DatabaseTransaction,
        entry: &LedgerEntry,
    ) -> Result<u64, RepositoryError>;

    /// Finds ledger entries by operation ID.
    async fn find_by_operation_id(
        &self,
        operation_id: &OperationId,
    ) -> Result<Vec<LedgerEntry>, RepositoryError>;

    /// Finds ledger entries by SKU ID with pagination.
    async fn find_by_sku(
        &self,
        sku_id: SkuId,
        limit: u64,
        offset: u64,
    ) -> Result<Vec<LedgerEntry>, RepositoryError>;
}
