//! Inventory repository implementation.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction,
    EntityTrait, QueryFilter, Set, Statement,
};

use crate::domain::{InventoryItem, Quantity, SkuId};
use crate::infrastructure::persistence::entity::inventory_items;

use super::error::RepositoryError;
use super::traits::InventoryRepository;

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
}
