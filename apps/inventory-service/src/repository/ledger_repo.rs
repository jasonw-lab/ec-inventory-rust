//! Ledger repository implementation.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::domain::{LedgerEntry, OperationId, OperationType, SkuId};
use crate::infrastructure::persistence::entity::inventory_ledger;

use super::error::RepositoryError;
use super::traits::LedgerRepository;

/// MySQL implementation of LedgerRepository.
pub struct LedgerRepositoryImpl {
    db: DatabaseConnection,
}

impl LedgerRepositoryImpl {
    /// Creates a new repository instance.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Converts a database model to a domain entity.
    fn to_domain(model: inventory_ledger::Model) -> Result<LedgerEntry, RepositoryError> {
        let operation_id = OperationId::new(&model.operation_id)?;
        let sku_id = SkuId::new(model.sku_id as u64)?;
        let operation_type = OperationType::try_from(model.operation_type.as_str())?;
        let created_at = Utc.from_utc_datetime(&model.created_at);
        let target_operation_id = model
            .target_operation_id
            .map(|s| OperationId::new(s))
            .transpose()?;

        Ok(LedgerEntry {
            id: Some(model.id as u64),
            operation_id,
            target_operation_id,
            sku_id,
            operation_type,
            change_amount: model.change_amount,
            before_quantity: model.before_quantity,
            after_quantity: model.after_quantity,
            reason: model.reason,
            created_at,
        })
    }
}

#[async_trait]
impl LedgerRepository for LedgerRepositoryImpl {
    async fn insert(
        &self,
        txn: &DatabaseTransaction,
        entry: &LedgerEntry,
    ) -> Result<u64, RepositoryError> {
        let active_model = inventory_ledger::ActiveModel {
            id: Set(Default::default()),
            operation_id: Set(entry.operation_id.value().to_string()),
            target_operation_id: Set(entry.target_operation_id.as_ref().map(|id| id.value().to_string())),
            sku_id: Set(entry.sku_id.value() as i64),
            operation_type: Set(entry.operation_type.as_str().to_string()),
            change_amount: Set(entry.change_amount),
            before_quantity: Set(entry.before_quantity),
            after_quantity: Set(entry.after_quantity),
            reason: Set(entry.reason.clone()),
            created_at: Set(entry.created_at.naive_utc()),
        };

        let result = active_model.insert(txn).await?;
        Ok(result.id as u64)
    }

    async fn find_by_operation_id(
        &self,
        operation_id: &OperationId,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        let models = inventory_ledger::Entity::find()
            .filter(inventory_ledger::Column::OperationId.eq(operation_id.value()))
            .order_by_asc(inventory_ledger::Column::Id)
            .all(&self.db)
            .await?;

        models.into_iter().map(Self::to_domain).collect()
    }

    async fn find_by_sku(
        &self,
        sku_id: SkuId,
        limit: u64,
        offset: u64,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        let models = inventory_ledger::Entity::find()
            .filter(inventory_ledger::Column::SkuId.eq(sku_id.value() as i64))
            .order_by_desc(inventory_ledger::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await?;

        models.into_iter().map(Self::to_domain).collect()
    }

    async fn count_by_sku(&self, sku_id: SkuId) -> Result<u64, RepositoryError> {
        let count = inventory_ledger::Entity::find()
            .filter(inventory_ledger::Column::SkuId.eq(sku_id.value() as i64))
            .count(&self.db)
            .await?;

        Ok(count)
    }
}
