//! Idempotency repository implementation.

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::domain::{
    IdempotencyRecord, OperationId, OperationStatus, OperationType, SkuId,
};
use crate::infrastructure::persistence::entity::operation_idempotency;

use super::error::RepositoryError;
use super::traits::{IdempotencyFilter, IdempotencyRepository};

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
        let sku_id = SkuId::new(model.sku_id)?;
        let operation_type = OperationType::try_from(model.operation_type.as_str())?;
        let target_operation_id = model
            .target_operation_id
            .map(|s| OperationId::new(s))
            .transpose()?;

        let status = match model.status.as_str() {
            "APPLIED" => OperationStatus::Applied,
            "SKIPPED" => OperationStatus::Skipped,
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
            seen_count: model.seen_count,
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
            sku_id: Set(record.sku_id.value()),
            operation_type: Set(record.operation_type.as_str().to_string()),
            quantity: Set(record.quantity),
            target_operation_id: Set(record.target_operation_id.as_ref().map(|id| id.value().to_string())),
            status: Set(record.status.as_str().to_string()),
            error_code: Set(record.error_code.clone()),
            error_message: Set(record.error_message.clone()),
            seen_count: Set(record.seen_count),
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

    async fn find_list(
        &self,
        filter: &IdempotencyFilter,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<IdempotencyRecord>, RepositoryError> {
        let mut query = operation_idempotency::Entity::find();

        // Apply operation ID filter
        if let Some(ref op_id) = filter.operation_id {
            if filter.operation_id_prefix {
                query = query.filter(operation_idempotency::Column::OperationId.starts_with(op_id));
            } else {
                query = query.filter(operation_idempotency::Column::OperationId.eq(op_id.clone()));
            }
        }

        // Apply status filter
        if let Some(ref statuses) = filter.statuses {
            if !statuses.is_empty() {
                let status_strs: Vec<String> = statuses.iter().map(|s| s.as_str().to_string()).collect();
                query = query.filter(operation_idempotency::Column::Status.is_in(status_strs));
            }
        }

        // Apply operation type filter
        if let Some(ref types) = filter.operation_types {
            if !types.is_empty() {
                let type_strs: Vec<String> = types.iter().map(|t| t.as_str().to_string()).collect();
                query = query.filter(operation_idempotency::Column::OperationType.is_in(type_strs));
            }
        }

        // Order by created_at descending
        let models = query
            .order_by_desc(operation_idempotency::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await?;

        models.into_iter().map(Self::to_domain).collect()
    }

    async fn count(&self, filter: &IdempotencyFilter) -> Result<u64, RepositoryError> {
        let mut query = operation_idempotency::Entity::find();

        // Apply operation ID filter
        if let Some(ref op_id) = filter.operation_id {
            if filter.operation_id_prefix {
                query = query.filter(operation_idempotency::Column::OperationId.starts_with(op_id));
            } else {
                query = query.filter(operation_idempotency::Column::OperationId.eq(op_id.clone()));
            }
        }

        // Apply status filter
        if let Some(ref statuses) = filter.statuses {
            if !statuses.is_empty() {
                let status_strs: Vec<String> = statuses.iter().map(|s| s.as_str().to_string()).collect();
                query = query.filter(operation_idempotency::Column::Status.is_in(status_strs));
            }
        }

        // Apply operation type filter
        if let Some(ref types) = filter.operation_types {
            if !types.is_empty() {
                let type_strs: Vec<String> = types.iter().map(|t| t.as_str().to_string()).collect();
                query = query.filter(operation_idempotency::Column::OperationType.is_in(type_strs));
            }
        }

        let count = query.count(&self.db).await?;
        Ok(count)
    }

    async fn find_by_id_readonly(
        &self,
        operation_id: &OperationId,
    ) -> Result<Option<IdempotencyRecord>, RepositoryError> {
        let result = operation_idempotency::Entity::find_by_id(operation_id.value().to_string())
            .one(&self.db)
            .await?;

        match result {
            Some(model) => Ok(Some(Self::to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn count_failed(&self) -> Result<u64, RepositoryError> {
        let count = operation_idempotency::Entity::find()
            .filter(operation_idempotency::Column::Status.eq("FAILED"))
            .count(&self.db)
            .await?;
        Ok(count)
    }
}
