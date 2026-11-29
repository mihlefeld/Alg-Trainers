use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS recap_progress (
                    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                    trainer_id TEXT NOT NULL,
                    progress_json JSONB,
                    updated_at TIMESTAMPTZ NOT NULL,
                    server_updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                    PRIMARY KEY (user_id, trainer_id)
                );

                CREATE INDEX IF NOT EXISTS idx_recap_progress_user_server_updated_at
                    ON recap_progress (user_id, server_updated_at);

                GRANT SELECT, INSERT, UPDATE ON recap_progress TO alg_trainers_app;

                ALTER TABLE recap_progress ENABLE ROW LEVEL SECURITY;
                ALTER TABLE recap_progress FORCE ROW LEVEL SECURITY;
                DROP POLICY IF EXISTS recap_progress_user_isolation ON recap_progress;
                CREATE POLICY recap_progress_user_isolation ON recap_progress
                    USING (user_id = NULLIF(current_setting('app.current_user_id', true), '')::uuid)
                    WITH CHECK (user_id = NULLIF(current_setting('app.current_user_id', true), '')::uuid);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, db: &SchemaManager) -> Result<(), DbErr> {
        db.get_connection()
            .execute_unprepared(
                r#"
                DROP TABLE IF EXISTS recap_progress;
                "#,
            )
            .await?;
        Ok(())
    }
}
