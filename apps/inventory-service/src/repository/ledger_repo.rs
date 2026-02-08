//! Ledger repository implementation.

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, Statement,
};

use crate::domain::{LedgerEntry, OperationId, OperationType, SkuId};
use crate::infrastructure::persistence::entity::inventory_ledger;

use super::error::RepositoryError;
use super::traits::{HourlyStats, LedgerFilter, LedgerRepository};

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

    async fn find_list(
        &self,
        filter: &LedgerFilter,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        let mut query = inventory_ledger::Entity::find();

        // Apply SKU ID filter
        if let Some(sku_id) = filter.sku_id {
            query = query.filter(inventory_ledger::Column::SkuId.eq(sku_id as i64));
        }

        // Apply operation types filter
        if let Some(ref types) = filter.operation_types {
            if !types.is_empty() {
                let type_strs: Vec<String> = types.iter().map(|t| t.as_str().to_string()).collect();
                query = query.filter(inventory_ledger::Column::OperationType.is_in(type_strs));
            }
        }

        // Apply date range filter
        if let Some(start) = filter.start_date {
            query = query.filter(inventory_ledger::Column::CreatedAt.gte(start.naive_utc()));
        }
        if let Some(end) = filter.end_date {
            query = query.filter(inventory_ledger::Column::CreatedAt.lte(end.naive_utc()));
        }

        // Apply operation ID prefix filter
        if let Some(ref prefix) = filter.operation_id_prefix {
            query = query.filter(inventory_ledger::Column::OperationId.starts_with(prefix));
        }

        // Order by created_at descending
        let models = query
            .order_by_desc(inventory_ledger::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await?;

        models.into_iter().map(Self::to_domain).collect()
    }

    async fn count(&self, filter: &LedgerFilter) -> Result<u64, RepositoryError> {
        let mut query = inventory_ledger::Entity::find();

        // Apply SKU ID filter
        if let Some(sku_id) = filter.sku_id {
            query = query.filter(inventory_ledger::Column::SkuId.eq(sku_id as i64));
        }

        // Apply operation types filter
        if let Some(ref types) = filter.operation_types {
            if !types.is_empty() {
                let type_strs: Vec<String> = types.iter().map(|t| t.as_str().to_string()).collect();
                query = query.filter(inventory_ledger::Column::OperationType.is_in(type_strs));
            }
        }

        // Apply date range filter
        if let Some(start) = filter.start_date {
            query = query.filter(inventory_ledger::Column::CreatedAt.gte(start.naive_utc()));
        }
        if let Some(end) = filter.end_date {
            query = query.filter(inventory_ledger::Column::CreatedAt.lte(end.naive_utc()));
        }

        // Apply operation ID prefix filter
        if let Some(ref prefix) = filter.operation_id_prefix {
            query = query.filter(inventory_ledger::Column::OperationId.starts_with(prefix));
        }

        let count = query.count(&self.db).await?;
        Ok(count)
    }

    async fn get_hourly_stats(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<HourlyStats>, RepositoryError> {
        // Use raw SQL for hourly aggregation
        let stmt = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::MySql,
            r#"
            SELECT
                DATE_FORMAT(created_at, '%Y-%m-%d %H:00:00') as hour,
                SUM(CASE WHEN operation_type = 'DECREASE' THEN 1 ELSE 0 END) as decrease_count,
                SUM(CASE WHEN operation_type = 'COMPENSATE' THEN 1 ELSE 0 END) as compensate_count
            FROM inventory_ledger
            WHERE created_at >= ? AND created_at < ?
            GROUP BY DATE_FORMAT(created_at, '%Y-%m-%d %H:00:00')
            ORDER BY hour ASC
            "#,
            [
                sea_orm::Value::ChronoDateTimeUtc(Some(Box::new(from))),
                sea_orm::Value::ChronoDateTimeUtc(Some(Box::new(to))),
            ],
        );

        let rows = self.db.query_all(stmt).await?;
        let mut stats = Vec::new();

        for row in rows {
            let hour_str: String = row.try_get("", "hour")?;
            let decrease_count: i64 = row.try_get("", "decrease_count").unwrap_or(0);
            let compensate_count: i64 = row.try_get("", "compensate_count").unwrap_or(0);

            // Parse the hour string back to DateTime
            let hour = chrono::NaiveDateTime::parse_from_str(&hour_str, "%Y-%m-%d %H:%M:%S")
                .map(|ndt| Utc.from_utc_datetime(&ndt))
                .unwrap_or_else(|_| Utc::now());

            stats.push(HourlyStats {
                hour,
                decrease_count: decrease_count as u64,
                compensate_count: compensate_count as u64,
            });
        }

        Ok(stats)
    }
}
