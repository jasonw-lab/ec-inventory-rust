//! Idempotency repository implementation.

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, QueryFilter, Set,
};

use crate::domain::{
    IdempotencyRecord, OperationId, OperationStatus, OperationType, SkuId,
};
use crate::infrastructure::persistence::entity::operation_idempotency;

use super::error::RepositoryError;
use super::traits::IdempotencyRepository;

/// MySQL implementation of IdempotencyRepository.
pub struct IdempotencyRepositoryImpl {
    db: DatabaseConnection,
}

impl IdempotencyRepositoryImpl {
    /// Creates a new repository instance.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Converts a database model to a domain entity.
    fn to_domain(model: operation_idempotency::Model) -> Result<IdempotencyRecord, RepositoryError> {
        let operation_id = OperationId::new(&model.operation_id)?;
        let sku_id = SkuId::new(model.sku_id as u64)?;
        let operation_type = OperationType::try_from(model.operation_type.as_str())?;
        let target_operation_id = model
            .target_operation_id
            .map(|s| OperationId::new(s))
            .transpose()?;

        let status = match model.status.as_str() {
            "APPLIED" => OperationStatus::Applied,
            "FAILED" => OperationStatus::Failed,
            _ => OperationStatus::Failed, // Default to failed for unknown status
        };

        let created_at = Utc.from_utc_datetime(&model.created_at);
        let last_seen_at = Utc.from_utc_datetime(&model.last_seen_at);

        Ok(IdempotencyRecord {
            operation_id,
            sku_id,
            operation_type,
            quantity: model.quantity,
            target_operation_id,
            status,
            error_code: model.error_code,
            error_message: model.error_message,
            seen_count: model.seen_count as u64,
            created_at,
            last_seen_at,
        })
    }
}

#[async_trait]
impl IdempotencyRepository for IdempotencyRepositoryImpl {
    async fn find_by_id(
        &self,
        txn: &DatabaseTransaction,
        operation_id: &OperationId,
    ) -> Result<Option<IdempotencyRecord>, RepositoryError> {
        let result = operation_idempotency::Entity::find_by_id(operation_id.value().to_string())
            .one(txn)
            .await?;

        match result {
            Some(model) => Ok(Some(Self::to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn insert(
        &self,
        txn: &DatabaseTransaction,
        record: &IdempotencyRecord,
    ) -> Result<(), RepositoryError> {
        let active_model = operation_idempotency::ActiveModel {
            operation_id: Set(record.operation_id.value().to_string()),
            sku_id: Set(record.sku_id.value() as i64),
            operation_type: Set(record.operation_type.as_str().to_string()),
            quantity: Set(record.quantity),
            target_operation_id: Set(record.target_operation_id.as_ref().map(|id| id.value().to_string())),
            status: Set(record.status.as_str().to_string()),
            error_code: Set(record.error_code.clone()),
            error_message: Set(record.error_message.clone()),
            seen_count: Set(record.seen_count as i64),
            created_at: Set(record.created_at.naive_utc()),
            last_seen_at: Set(record.last_seen_at.naive_utc()),
        };

        active_model.insert(txn).await?;
        Ok(())
    }

    async fn check_conflict(
        &self,
        txn: &DatabaseTransaction,
        operation_id: &OperationId,
        sku_id: SkuId,
        operation_type: OperationType,
        quantity: i32,
        target_operation_id: Option<&OperationId>,
    ) -> Result<Option<IdempotencyRecord>, RepositoryError> {
        let existing = self.find_by_id(txn, operation_id).await?;

        match existing {
            Some(record) => {
                if record.conflicts_with(sku_id, operation_type, quantity, target_operation_id) {
                    // Return the conflicting record
                    Ok(Some(record))
                } else {
                    // Same parameters, no conflict (idempotent replay)
                    Ok(Some(record))
                }
            }
            None => Ok(None),
        }
    }

    async fn delete_before(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError> {
        let result = operation_idempotency::Entity::delete_many()
            .filter(operation_idempotency::Column::CreatedAt.lt(before.naive_utc()))
            .exec(&self.db)
            .await?;

        Ok(result.rows_affected)
    }
}
