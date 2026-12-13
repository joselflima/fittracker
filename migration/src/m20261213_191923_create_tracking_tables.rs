use sea_orm_migration::{prelude::*, sea_orm::ConnectionTrait};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(
            "CREATE TABLE water_entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                user_id INTEGER NOT NULL REFERENCES users(id),
                milliliters INTEGER NOT NULL CHECK (milliliters > 0),
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX water_user_created ON water_entries(user_id, created_at);
            CREATE TABLE sleep_entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                user_id INTEGER NOT NULL REFERENCES users(id),
                day TEXT NOT NULL,
                minutes INTEGER NOT NULL CHECK (minutes BETWEEN 0 AND 1440),
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                UNIQUE (user_id, day)
            );
            CREATE TABLE weekly_workout_templates (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                user_id INTEGER NOT NULL REFERENCES users(id),
                weekday INTEGER NOT NULL CHECK (weekday BETWEEN 0 AND 6),
                exercise_names TEXT NOT NULL CHECK (json_valid(exercise_names)),
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                UNIQUE (user_id, weekday)
            );
            CREATE TABLE workouts (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                user_id INTEGER NOT NULL REFERENCES users(id),
                kind TEXT NOT NULL CHECK (kind IN ('strength', 'running')),
                started_at TEXT NOT NULL,
                finished_at TEXT,
                paused_at TEXT,
                paused_duration_ms BIGINT NOT NULL DEFAULT 0,
                planned_exercises TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(planned_exercises)),
                distance_km TEXT,
                run_duration INTEGER,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX workouts_user_started ON workouts(user_id, started_at);
            CREATE UNIQUE INDEX one_open_workout_per_user ON workouts(user_id) WHERE finished_at IS NULL;
            CREATE TABLE lifting_sets (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                workout_id INTEGER NOT NULL REFERENCES workouts(id) ON DELETE CASCADE,
                exercise TEXT NOT NULL,
                reps INTEGER NOT NULL CHECK (reps > 0),
                weight TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX lifting_sets_workout ON lifting_sets(workout_id);
            CREATE TABLE lab_results (
                id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                user_id INTEGER NOT NULL REFERENCES users(id),
                indicator TEXT NOT NULL,
                unit TEXT NOT NULL,
                value TEXT NOT NULL,
                measured_on TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX lab_results_user_date ON lab_results(user_id, measured_on);",
        ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE lab_results;
             DROP TABLE lifting_sets;
             DROP TABLE workouts;
             DROP TABLE weekly_workout_templates;
             DROP TABLE sleep_entries;
             DROP TABLE water_entries;",
            )
            .await?;
        Ok(())
    }
}
