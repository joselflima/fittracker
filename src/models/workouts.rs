use chrono::{Datelike, Utc};
use loco_rs::prelude::*;
use rust_decimal::{prelude::ToPrimitive, Decimal, RoundingStrategy};
use sea_orm::{ConnectionTrait, Select, Set};

use super::_entities::lifting_sets;
use super::tracking::{clean, decimal, invalid, local_day, routine_snapshot, stamp, stored_time};
use crate::dtos::tracker::{FinishWorkout, LiftingSet, Workout, WorkoutDetails, WorkoutKind};

pub use super::_entities::workouts::{ActiveModel, Column, Entity, Model};

impl TryFrom<Model> for Workout {
    type Error = Error;

    fn try_from(row: Model) -> Result<Self> {
        let pace_seconds = row
            .distance_km
            .as_deref()
            .and_then(|km| km.parse::<Decimal>().ok())
            .filter(|km| *km > Decimal::ZERO)
            .zip(row.run_duration)
            .and_then(|(km, duration)| Decimal::from(duration).checked_div(km))
            .and_then(|pace| {
                pace.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
                    .to_i64()
            });
        Ok(Self {
            id: row.id,
            kind: if row.kind == "running" {
                WorkoutKind::Running
            } else {
                WorkoutKind::Strength
            },
            started_at: row.started_at,
            paused_at: row.paused_at,
            finished_at: row.finished_at,
            paused_duration_ms: row.paused_duration_ms,
            planned_exercises: serde_json::from_str(&row.planned_exercises)?,
            distance_km: row.distance_km,
            run_duration: row.run_duration,
            pace_seconds,
        })
    }
}

impl Model {
    pub fn owned(user_id: i64) -> Select<Entity> {
        Entity::find().filter(Column::UserId.eq(user_id))
    }

    async fn find_owned(db: &impl ConnectionTrait, user_id: i64, id: i64) -> Result<Self> {
        Self::owned(user_id)
            .filter(Column::Id.eq(id))
            .one(db)
            .await?
            .ok_or(Error::NotFound)
    }

    pub async fn open(db: &impl ConnectionTrait, user_id: i64) -> Result<Option<Self>> {
        Ok(Self::owned(user_id)
            .filter(Column::FinishedAt.is_null())
            .one(db)
            .await?)
    }

    pub async fn list(db: &DatabaseConnection, user_id: i64) -> Result<Vec<Workout>> {
        Self::owned(user_id)
            .order_by_desc(Column::StartedAt)
            .order_by_desc(Column::Id)
            .all(db)
            .await?
            .into_iter()
            .map(Workout::try_from)
            .collect()
    }

    pub async fn details(db: &DatabaseConnection, user_id: i64, id: i64) -> Result<WorkoutDetails> {
        let tx = db.begin().await?;
        let workout = Self::find_owned(&tx, user_id, id).await?;
        let sets = workout
            .find_related(lifting_sets::Entity)
            .order_by_asc(lifting_sets::Column::Id)
            .all(&tx)
            .await?
            .into_iter()
            .map(|row| LiftingSet {
                exercise: row.exercise,
                reps: row.reps,
                weight: row.weight,
            })
            .collect();
        tx.commit().await?;
        Ok(WorkoutDetails {
            workout: workout.try_into()?,
            sets,
        })
    }

    pub async fn start(
        db: &DatabaseConnection,
        user_id: i64,
        kind: WorkoutKind,
    ) -> Result<Workout> {
        let tx = db.begin().await?;
        if let Some(row) = Self::open(&tx, user_id).await? {
            tx.commit().await?;
            return row.try_into();
        }
        let time = Utc::now();
        let (kind, planned_exercises) = match kind {
            WorkoutKind::Running => ("running", "[]".into()),
            WorkoutKind::Strength => (
                "strength",
                routine_snapshot(
                    &tx,
                    user_id,
                    local_day(time).weekday().num_days_from_sunday(),
                )
                .await?,
            ),
        };
        let now = stamp(time);
        let row = ActiveModel {
            user_id: Set(user_id),
            kind: Set(kind.into()),
            started_at: Set(now.clone()),
            planned_exercises: Set(planned_exercises),
            paused_duration_ms: Set(0),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&tx)
        .await?;
        tx.commit().await?;
        row.try_into()
    }

    pub async fn transition(
        db: &DatabaseConnection,
        user_id: i64,
        id: i64,
        action: WorkoutAction,
    ) -> Result<Workout> {
        let tx = db.begin().await?;
        let row = Self::find_owned(&tx, user_id, id).await?;
        if row.finished_at.is_some() {
            tx.commit().await?;
            return row.try_into();
        }

        let now = Utc::now();
        let mut changes = row.clone().into_active_model();
        match action {
            WorkoutAction::Pause if row.paused_at.is_none() => {
                changes.paused_at = Set(Some(stamp(now)))
            }
            WorkoutAction::Resume if row.paused_at.is_some() => {
                changes.paused_duration_ms = Set(row.paused_through(now)?);
                changes.paused_at = Set(None);
            }
            WorkoutAction::Finish(input) => {
                let paused = row.paused_through(now)?;
                if row.kind == "running" {
                    let elapsed_ms = (now - stored_time(&row.started_at)?)
                        .num_milliseconds()
                        .saturating_sub(paused);
                    let (distance, duration) = running_result(input, elapsed_ms)?;
                    changes.distance_km = Set(Some(distance));
                    changes.run_duration = Set(Some(duration));
                } else if row
                    .find_related(lifting_sets::Entity)
                    .one(&tx)
                    .await?
                    .is_none()
                {
                    return Err(invalid("Adicione uma série antes de finalizar."));
                }
                changes.paused_duration_ms = Set(paused);
                changes.paused_at = Set(None);
                changes.finished_at = Set(Some(stamp(now)));
            }
            _ => {
                tx.commit().await?;
                return row.try_into();
            }
        }
        changes.updated_at = Set(stamp(now));
        let updated = changes.update(&tx).await?;
        tx.commit().await?;
        updated.try_into()
    }

    fn paused_through(&self, now: chrono::DateTime<Utc>) -> Result<i64> {
        let current_pause = self
            .paused_at
            .as_deref()
            .map(stored_time)
            .transpose()?
            .map_or(0, |start| (now - start).num_milliseconds().max(0));
        Ok(self.paused_duration_ms.saturating_add(current_pause))
    }

    pub async fn cancel(db: &DatabaseConnection, user_id: i64, id: i64) -> Result<()> {
        let tx = db.begin().await?;
        let workout = Self::find_owned(&tx, user_id, id).await?;
        if workout.finished_at.is_none() {
            workout.delete(&tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn add_set(
        db: &DatabaseConnection,
        user_id: i64,
        id: i64,
        input: LiftingSet,
    ) -> Result<LiftingSet> {
        let tx = db.begin().await?;
        let workout = Self::find_owned(&tx, user_id, id).await?;
        let message = "Confira o exercício, as repetições e a carga do treino em andamento.";
        let exercise = clean(&input.exercise);
        let weight = decimal(&input.weight, message)?;
        if workout.finished_at.is_some()
            || workout.kind != "strength"
            || exercise.is_empty()
            || exercise.chars().count() > 100
            || input.reps < 1
            || weight < Decimal::ZERO
        {
            return Err(invalid(message));
        }
        let weight = weight.to_string();
        let now = stamp(Utc::now());
        lifting_sets::ActiveModel {
            workout_id: Set(id),
            exercise: Set(exercise.clone()),
            reps: Set(input.reps),
            weight: Set(weight.clone()),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(&tx)
        .await?;
        tx.commit().await?;
        Ok(LiftingSet {
            exercise,
            reps: input.reps,
            weight,
        })
    }
}

pub enum WorkoutAction {
    Pause,
    Resume,
    Finish(FinishWorkout),
}

fn running_result(input: FinishWorkout, elapsed_ms: i64) -> Result<(String, i64)> {
    let message = "Confira a distância e o tempo de corrida.";
    let distance = decimal(input.distance_km.as_deref().unwrap_or_default(), message)?;
    let duration = match (input.run_minutes, input.run_seconds) {
        (None, None) => elapsed_ms.max(0).saturating_add(500) / 1000,
        (minutes, seconds) => {
            let minutes = minutes.unwrap_or(0);
            let seconds = seconds.unwrap_or(0);
            if minutes < 0 || !(0..=59).contains(&seconds) {
                return Err(invalid(message));
            }
            i64::from(minutes) * 60 + i64::from(seconds)
        }
    };
    if distance <= Decimal::ZERO || duration == 0 {
        return Err(invalid(message));
    }
    Ok((distance.to_string(), duration))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pace_rounds_half_seconds_up() {
        let row = Model {
            id: 1,
            user_id: 1,
            kind: "running".into(),
            started_at: "2026-11-24T12:00:00.000000Z".into(),
            finished_at: Some("2026-11-24T12:00:45.000000Z".into()),
            paused_at: None,
            paused_duration_ms: 0,
            planned_exercises: "[]".into(),
            distance_km: Some("2".into()),
            run_duration: Some(45),
            created_at: "2026-11-24T12:00:00.000000Z".into(),
            updated_at: "2026-11-24T12:00:45.000000Z".into(),
        };
        assert_eq!(Workout::try_from(row).unwrap().pace_seconds, Some(23));
    }
}
