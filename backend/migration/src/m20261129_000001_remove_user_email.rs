use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE users DROP COLUMN IF EXISTS email;
                CREATE UNIQUE INDEX IF NOT EXISTS idx_users_wca_id
                    ON users (wca_id)
                    WHERE wca_id IS NOT NULL;
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.get_connection()
            .execute_unprepared(
                r#"
                DROP INDEX IF EXISTS idx_users_wca_id;
                ALTER TABLE users ADD COLUMN IF NOT EXISTS email TEXT;
                "#,
            )
            .await?;
        Ok(())
    }
}
