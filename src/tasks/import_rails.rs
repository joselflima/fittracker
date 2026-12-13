use std::path::Path;

use chrono::{NaiveDateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{DbBackend, Statement, Value};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteConnection},
    Connection, Row,
};

use crate::models::tracking::stamp;

pub struct ImportRails;

#[async_trait]
impl Task for ImportRails {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "import_rails".into(),
            detail: "Importar uma cópia SQLite do Rails para um banco FitTracker vazio".into(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let path = vars.cli_arg("source")?;
        let counts = import(&ctx.db, Path::new(path)).await?;
        for (table, count) in counts {
            println!("{table}: {count}");
        }
        Ok(())
    }
}

const TABLES: &[(&str, &[&str])] = &[
    (
        "users",
        &[
            "id",
            "email",
            "password_digest",
            "display_name",
            "birth_date",
            "weight_kg",
            "height_cm",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "water_entries",
        &["id", "user_id", "milliliters", "created_at", "updated_at"],
    ),
    (
        "sleep_entries",
        &[
            "id",
            "user_id",
            "day",
            "minutes",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "weekly_workout_templates",
        &[
            "id",
            "user_id",
            "weekday",
            "exercise_names",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "workouts",
        &[
            "id",
            "user_id",
            "kind",
            "started_at",
            "finished_at",
            "paused_at",
            "paused_duration_ms",
            "planned_exercises",
            "distance_km",
            "run_duration",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "lifting_sets",
        &[
            "id",
            "workout_id",
            "exercise",
            "reps",
            "weight",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "lab_results",
        &[
            "id",
            "user_id",
            "indicator",
            "unit",
            "value",
            "measured_on",
            "created_at",
            "updated_at",
        ],
    ),
];

pub async fn import(db: &DatabaseConnection, source: &Path) -> Result<Vec<(&'static str, usize)>> {
    let mut source = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(source)
            .read_only(true)
            .create_if_missing(false),
    )
    .await?;
    let mut snapshot = source.begin().await?;
    let tx = db.begin().await?;
    let mut counts = Vec::new();

    for &(table, _) in TABLES {
        let sql = format!("SELECT count(*) AS count FROM {table}");
        let count: i64 = tx
            .query_one_raw(Statement::from_string(DbBackend::Sqlite, sql))
            .await?
            .ok_or_else(|| Error::string("Não foi possível verificar o destino."))?
            .try_get("", "count")?;
        if count != 0 {
            return Err(Error::string("O destino já contém dados FitTracker."));
        }
    }

    for &(table, columns) in TABLES {
        let available: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
            .bind(table)
            .fetch_all(&mut *snapshot)
            .await?;
        if available.is_empty() && table == "weekly_workout_templates" {
            counts.push((table, 0));
            continue;
        }
        let select = columns
            .iter()
            .map(|&column| {
                if available.iter().any(|name| name == column) {
                    return Ok(format!("CAST({column} AS TEXT) AS {column}"));
                }
                let fallback = match (table, column) {
                    ("users", "display_name" | "birth_date" | "weight_kg" | "height_cm")
                    | ("workouts", "paused_at") => "NULL",
                    ("workouts", "paused_duration_ms") => "'0'",
                    ("workouts", "planned_exercises") => "'[]'",
                    _ => {
                        return Err(Error::string(&format!(
                            "Coluna de origem ausente: {table}.{column}"
                        )))
                    }
                };
                Ok(format!("{fallback} AS {column}"))
            })
            .collect::<Result<Vec<_>>>()?
            .join(", ");
        // Table and column names come exclusively from the static TABLES list.
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {select} FROM {table} ORDER BY id"
        )))
        .fetch_all(&mut *snapshot)
        .await?;
        let placeholders = vec!["?"; columns.len()].join(", ");
        let sql = format!(
            "INSERT INTO {table} ({}) VALUES ({placeholders})",
            columns.join(", ")
        );
        for row in &rows {
            let values = columns
                .iter()
                .map(|&column| {
                    let input: Option<String> = row.try_get(column)?;
                    if column.ends_with("_at") {
                        return input
                            .map(|value| convert_timestamp(&value))
                            .transpose()
                            .map(Value::from);
                    }
                    Ok(Value::from(input))
                })
                .collect::<Result<Vec<_>>>()?;
            tx.execute_raw(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                &sql,
                values,
            ))
            .await?;
        }
        let count: i64 = tx
            .query_one_raw(Statement::from_string(
                DbBackend::Sqlite,
                format!("SELECT count(*) AS count FROM {table}"),
            ))
            .await?
            .ok_or_else(|| Error::string("Não foi possível verificar a importação."))?
            .try_get("", "count")?;
        if usize::try_from(count).ok() != Some(rows.len()) {
            return Err(Error::string(
                "As contagens de origem e destino não coincidem.",
            ));
        }
        counts.push((table, rows.len()));
    }

    if tx
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "PRAGMA foreign_key_check",
        ))
        .await?
        .is_some()
    {
        return Err(Error::string("A importação contém vínculos inválidos."));
    }
    snapshot.commit().await?;
    tx.commit().await?;
    Ok(counts)
}

fn convert_timestamp(value: &str) -> Result<String> {
    let time = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f").map_err(Error::wrap)?;
    Ok(stamp(
        time.and_local_timezone(Utc)
            .single()
            .ok_or_else(|| Error::string("Data inválida."))?,
    ))
}
