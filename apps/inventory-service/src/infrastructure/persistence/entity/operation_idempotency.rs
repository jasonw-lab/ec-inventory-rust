//! SeaORM entity for operation_idempotency table.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "operation_idempotency")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false, column_type = "String(StringLen::N(128))")]
    pub operation_id: String,
    pub sku_id: i64,
    #[sea_orm(column_name = "type")]
    pub operation_type: String,
    pub quantity: i32,
    #[sea_orm(column_type = "String(StringLen::N(128))", nullable)]
    pub target_operation_id: Option<String>,
    pub status: String,
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
