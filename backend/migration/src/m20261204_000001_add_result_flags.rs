use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.alter_table(
            Table::alter()
                .table(Results::Table)
                .add_column(
                    ColumnDef::new(Results::HintOpened)
                        .boolean()
                        .not_null()
                        .default(false),
                )
                .add_column(
                    ColumnDef::new(Results::Invalidated)
                        .boolean()
                        .not_null()
                        .default(false),
                )
                .add_column(
                    ColumnDef::new(Results::HintOpenedAfter)
                        .boolean()
                        .not_null()
                        .default(false),
                )
                .to_owned(),
        )
        .await
    }

    async fn down(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.alter_table(
            Table::alter()
                .table(Results::Table)
                .drop_column(Results::HintOpened)
                .drop_column(Results::Invalidated)
                .drop_column(Results::HintOpenedAfter)
                .to_owned(),
        )
        .await
    }
}

#[derive(DeriveIden)]
enum Results {
    Table,
    HintOpened,
    Invalidated,
    HintOpenedAfter,
}
