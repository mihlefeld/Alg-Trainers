use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const VISIBILITY_CONSTRAINT: &str = "trainers_case_visibility_check";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.alter_table(
            Table::alter()
                .table(Trainers::Table)
                .add_column(
                    ColumnDef::new(Trainers::IncludeName)
                        .boolean()
                        .not_null()
                        .default(false),
                )
                .add_column(
                    ColumnDef::new(Trainers::IncludeImage)
                        .boolean()
                        .not_null()
                        .default(true),
                )
                .to_owned(),
        )
        .await?;
        db.get_connection()
            .execute_unprepared(&format!(
                "ALTER TABLE trainers ADD CONSTRAINT {VISIBILITY_CONSTRAINT} \
                 CHECK (include_name OR include_image)"
            ))
            .await?;
        Ok(())
    }

    async fn down(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.get_connection()
            .execute_unprepared(&format!(
                "ALTER TABLE trainers DROP CONSTRAINT {VISIBILITY_CONSTRAINT}"
            ))
            .await?;
        db.alter_table(
            Table::alter()
                .table(Trainers::Table)
                .drop_column(Trainers::IncludeName)
                .drop_column(Trainers::IncludeImage)
                .to_owned(),
        )
        .await
    }
}

#[derive(DeriveIden)]
enum Trainers {
    Table,
    IncludeName,
    IncludeImage,
}
