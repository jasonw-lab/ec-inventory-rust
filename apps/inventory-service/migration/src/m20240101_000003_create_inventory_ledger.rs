use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(InventoryLedger::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(InventoryLedger::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::OperationId)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::SkuId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::OperationType)
                            .enumeration(
                                Alias::new("ledger_operation_type"),
                                ["DECREASE", "COMPENSATE", "INITIAL_LOAD", "ADJUSTMENT"],
                            )
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::ChangeAmount)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::BeforeQuantity)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::AfterQuantity)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(InventoryLedger::CreatedAt)
                            .date_time()
                            .not_null(),
                    )
                    .index(
                        Index::create()
                            .name("idx_operation_id")
                            .col(InventoryLedger::OperationId),
                    )
                    .index(
                        Index::create()
                            .name("idx_sku_created")
                            .col(InventoryLedger::SkuId)
                            .col(InventoryLedger::CreatedAt),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(InventoryLedger::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum InventoryLedger {
    Table,
    Id,
    OperationId,
    SkuId,
    OperationType,
    ChangeAmount,
    BeforeQuantity,
    AfterQuantity,
    CreatedAt,
}
