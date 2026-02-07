use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(OperationIdempotency::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(OperationIdempotency::OperationId)
                            .string_len(128)
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::SkuId)
                            .big_unsigned()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::Type)
                            .enumeration(
                                Alias::new("operation_type"),
                                ["DECREASE", "COMPENSATE", "INQUIRE"],
                            )
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::Quantity)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::TargetOperationId)
                            .string_len(128)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::Status)
                            .enumeration(
                                Alias::new("operation_status"),
                                ["APPLIED", "SKIPPED", "FAILED"],
                            )
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::CreatedAt)
                            .date_time()
                            .not_null(),
                    )
                    .index(
                        Index::create()
                            .unique()
                            .name("idx_operation_sku")
                            .col(OperationIdempotency::OperationId)
                            .col(OperationIdempotency::SkuId),
                    )
                    .index(
                        Index::create()
                            .name("idx_created_at")
                            .col(OperationIdempotency::CreatedAt),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(OperationIdempotency::Table)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum OperationIdempotency {
    Table,
    OperationId,
    SkuId,
    Type,
    Quantity,
    TargetOperationId,
    Status,
    CreatedAt,
}
