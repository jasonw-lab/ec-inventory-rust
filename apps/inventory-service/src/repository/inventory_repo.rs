//! Inventory repository implementation.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, Statement,
};

use crate::domain::{InventoryItem, Quantity, SkuId};
use crate::infrastructure::persistence::entity::inventory_items;

use super::error::RepositoryError;
use super::traits::{InventoryFilter, InventoryRepository, InventorySort, StockStatusFilter};

/// MySQL implementation of InventoryRepository.
pub struct InventoryRepositoryImpl {
    db: DatabaseConnection,
}

impl InventoryRepositoryImpl {
    /// Creates a new repository instance.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Converts a database model to a domain entity.
    fn to_domain(model: inventory_items::Model) -> Result<InventoryItem, RepositoryError> {
        let sku_id = SkuId::new(model.sku_id as u64)?;
        let quantity = Quantity::new(model.quantity)?;
        let created_at = Utc.from_utc_datetime(&model.created_at);
        let last_updated_at = Utc.from_utc_datetime(&model.last_updated_at);

        Ok(InventoryItem::new(
            sku_id,
            quantity,
            created_at,
            last_updated_at,
        ))
    }
}

#[async_trait]
impl InventoryRepository for InventoryRepositoryImpl {
    async fn find_for_update(
        &self,
        txn: &DatabaseTransaction,
        sku_id: SkuId,
    ) -> Result<Option<InventoryItem>, RepositoryError> {
        // Use raw SQL for SELECT ... FOR UPDATE (pessimistic locking)
        let stmt = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::MySql,
            r#"SELECT sku_id, quantity, created_at, last_updated_at
               FROM inventory_items
               WHERE sku_id = ?
               FOR UPDATE"#,
            [sea_orm::Value::BigInt(Some(sku_id.value() as i64))],
        );

        let result = txn.query_one(stmt).await?;

        match result {
            Some(row) => {
                let sku_id_val: i64 = row.try_get("", "sku_id")?;
                let quantity: i32 = row.try_get("", "quantity")?;
                let created_at: chrono::NaiveDateTime = row.try_get("", "created_at")?;
                let last_updated_at: chrono::NaiveDateTime = row.try_get("", "last_updated_at")?;

                let model = inventory_items::Model {
                    sku_id: sku_id_val,
                    quantity,
                    created_at,
                    last_updated_at,
                };
                Ok(Some(Self::to_domain(model)?))
            }
            None => Ok(None),
        }
    }

    async fn find_by_id(&self, sku_id: SkuId) -> Result<Option<InventoryItem>, RepositoryError> {
        let result = inventory_items::Entity::find_by_id(sku_id.value() as i64)
            .one(&self.db)
            .await?;

        match result {
            Some(model) => Ok(Some(Self::to_domain(model)?)),
            None => Ok(None),
        }
    }

    async fn update(
        &self,
        txn: &DatabaseTransaction,
        item: &InventoryItem,
    ) -> Result<u64, RepositoryError> {
        let active_model = inventory_items::ActiveModel {
            sku_id: Set(item.sku_id.value() as i64),
            quantity: Set(item.quantity.value()),
            created_at: Set(item.created_at.naive_utc()),
            last_updated_at: Set(item.last_updated_at.naive_utc()),
        };

        let result = inventory_items::Entity::update(active_model)
            .filter(inventory_items::Column::SkuId.eq(item.sku_id.value() as i64))
            .exec(txn)
            .await?;

        // SeaORM update returns the model, not affected rows
        // We consider it successful if no error occurred
        let _ = result;
        Ok(1)
    }

    async fn create(
        &self,
        txn: &DatabaseTransaction,
        item: &InventoryItem,
    ) -> Result<(), RepositoryError> {
        let active_model = inventory_items::ActiveModel {
            sku_id: Set(item.sku_id.value() as i64),
            quantity: Set(item.quantity.value()),
            created_at: Set(item.created_at.naive_utc()),
            last_updated_at: Set(item.last_updated_at.naive_utc()),
        };

        active_model.insert(txn).await?;
        Ok(())
    }

    async fn find_list(
        &self,
        filter: &InventoryFilter,
        sort: InventorySort,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<InventoryItem>, RepositoryError> {
        let mut query = inventory_items::Entity::find();

        // Apply SKU ID filter
        if let Some(sku_id) = filter.sku_id {
            query = query.filter(inventory_items::Column::SkuId.eq(sku_id as i64));
        }

        // Apply stock status filter
        if let Some(status) = &filter.stock_status {
            query = match status {
                StockStatusFilter::OutOfStock => {
                    query.filter(inventory_items::Column::Quantity.eq(0))
                }
                StockStatusFilter::LowStock(threshold) => {
                    query.filter(inventory_items::Column::Quantity.gt(0))
                        .filter(inventory_items::Column::Quantity.lt(*threshold))
                }
                StockStatusFilter::Normal(threshold) => {
                    query.filter(inventory_items::Column::Quantity.gte(*threshold))
                }
            };
        }

        // Apply sorting
        query = match sort {
            InventorySort::SkuAsc => query.order_by_asc(inventory_items::Column::SkuId),
            InventorySort::QuantityAsc => query.order_by_asc(inventory_items::Column::Quantity),
            InventorySort::UpdatedDesc => query.order_by_desc(inventory_items::Column::LastUpdatedAt),
        };

        // Apply pagination
        let models = query
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await?;

        models.into_iter().map(Self::to_domain).collect()
    }

    async fn count(&self, filter: &InventoryFilter) -> Result<u64, RepositoryError> {
        let mut query = inventory_items::Entity::find();

        // Apply SKU ID filter
        if let Some(sku_id) = filter.sku_id {
            query = query.filter(inventory_items::Column::SkuId.eq(sku_id as i64));
        }

        // Apply stock status filter
        if let Some(status) = &filter.stock_status {
            query = match status {
                StockStatusFilter::OutOfStock => {
                    query.filter(inventory_items::Column::Quantity.eq(0))
                }
                StockStatusFilter::LowStock(threshold) => {
                    query.filter(inventory_items::Column::Quantity.gt(0))
                        .filter(inventory_items::Column::Quantity.lt(*threshold))
                }
                StockStatusFilter::Normal(threshold) => {
                    query.filter(inventory_items::Column::Quantity.gte(*threshold))
                }
            };
        }

        let count = query.count(&self.db).await?;
        Ok(count)
    }

    async fn count_all(&self) -> Result<u64, RepositoryError> {
        let count = inventory_items::Entity::find().count(&self.db).await?;
        Ok(count)
    }

    async fn count_out_of_stock(&self) -> Result<u64, RepositoryError> {
        let count = inventory_items::Entity::find()
            .filter(inventory_items::Column::Quantity.eq(0))
            .count(&self.db)
            .await?;
        Ok(count)
    }

    async fn count_low_stock(&self, threshold: i32) -> Result<u64, RepositoryError> {
        let count = inventory_items::Entity::find()
            .filter(inventory_items::Column::Quantity.gt(0))
            .filter(inventory_items::Column::Quantity.lt(threshold))
            .count(&self.db)
            .await?;
        Ok(count)
    }
}
