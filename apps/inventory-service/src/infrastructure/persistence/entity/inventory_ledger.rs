//! SeaORM entity for inventory_ledger table.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "inventory_ledger")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: u64,
    #[sea_orm(column_type = "String(StringLen::N(128))")]
    pub operation_id: String,
    #[sea_orm(column_type = "String(StringLen::N(128))", nullable)]
    pub target_operation_id: Option<String>,
    pub sku_id: u64,
    pub operation_type: String,
    pub change_amount: i32,
    pub before_quantity: i32,
    pub after_quantity: i32,
    #[sea_orm(column_type = "String(StringLen::N(255))", nullable)]
    pub reason: Option<String>,
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
