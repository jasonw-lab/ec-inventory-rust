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
                        ColumnDef::new(OperationIdempotency::OperationType)
                            .enumeration(
                                Alias::new("operation_type"),
                                ["DECREASE", "COMPENSATE", "INITIAL_LOAD", "ADJUSTMENT"],
                            )
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::Quantity)
                            .integer()
                            .not_null()
                            .check(Expr::col(OperationIdempotency::Quantity).gt(0)),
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
                        ColumnDef::new(OperationIdempotency::ErrorCode)
                            .string_len(64)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::ErrorMessage)
                            .string_len(255)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::SeenCount)
                            .big_unsigned()
                            .not_null()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::CreatedAt)
                            .date_time()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationIdempotency::LastSeenAt)
                            .date_time()
                            .not_null(),
                    )
                    .index(
                        Index::create()
                            .name("idx_operation_idempotency_created_at")
                            .col(OperationIdempotency::CreatedAt),
                    )
                    .index(
                        Index::create()
                            .name("idx_operation_idempotency_sku_created_at")
                            .col(OperationIdempotency::SkuId)
                            .col(OperationIdempotency::CreatedAt),
                    )
                    .index(
                        Index::create()
                            .name("idx_operation_idempotency_target_operation_id")
                            .col(OperationIdempotency::TargetOperationId),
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
    OperationType,
    Quantity,
    TargetOperationId,
    Status,
    ErrorCode,
    ErrorMessage,
    SeenCount,
    CreatedAt,
    LastSeenAt,
}
