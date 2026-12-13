use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Profile {
    pub display_name: Option<String>,
    pub birth_date: Option<String>,
    pub weight_kg: Option<String>,
    pub height_cm: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Today {
    pub day: String,
    #[ts(type = "number")]
    pub water_ml: i64,
    #[ts(type = "number | null")]
    pub sleep_minutes: Option<i64>,
    pub estimate_ml: Option<i32>,
    pub underage: bool,
    pub active: Option<Workout>,
    pub workouts: Vec<Workout>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct WaterInput {
    #[ts(type = "number")]
    pub milliliters: i64,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct SleepInput {
    pub hours: i32,
    pub minutes: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub enum WorkoutKind {
    Strength,
    Running,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct StartWorkout {
    pub kind: WorkoutKind,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Workout {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: WorkoutKind,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub paused_at: Option<String>,
    #[ts(type = "number")]
    pub paused_duration_ms: i64,
    pub planned_exercises: Vec<String>,
    pub distance_km: Option<String>,
    #[ts(type = "number | null")]
    pub run_duration: Option<i64>,
    #[ts(type = "number | null")]
    pub pace_seconds: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct WorkoutDetails {
    pub workout: Workout,
    pub sets: Vec<LiftingSet>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct FinishWorkout {
    pub distance_km: Option<String>,
    pub run_minutes: Option<i32>,
    pub run_seconds: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct LiftingSet {
    pub exercise: String,
    #[ts(type = "number")]
    pub reps: i64,
    pub weight: String,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct RoutineInput {
    pub exercises: String,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Routine {
    pub weekday: i32,
    pub exercise_names: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct LabResult {
    pub indicator: String,
    pub unit: String,
    pub value: String,
    pub measured_on: String,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct WaterPoint {
    pub day: String,
    #[ts(type = "number")]
    pub milliliters: i64,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct LoadPoint {
    pub day: String,
    pub weight: String,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct ExerciseHistory {
    pub name: String,
    pub days: Vec<LoadPoint>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Progress {
    pub water: Vec<WaterPoint>,
    pub exercises: Vec<ExerciseHistory>,
}

#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../frontend/src/bindings/")]
pub struct Account {
    pub email: String,
}
