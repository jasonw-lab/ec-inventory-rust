pub use sea_orm_migration::prelude::*;

mod m20240101_000001_create_inventory_items;
mod m20240101_000002_create_operation_idempotency;
mod m20240101_000003_create_inventory_ledger;
mod m20240101_000004_create_products;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20240101_000001_create_inventory_items::Migration),
            Box::new(m20240101_000002_create_operation_idempotency::Migration),
            Box::new(m20240101_000003_create_inventory_ledger::Migration),
            Box::new(m20240101_000004_create_products::Migration),
        ]
    }
}
