use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, NaiveDate, SecondsFormat, TimeZone, Utc};
use chrono_tz::America::Sao_Paulo;
use loco_rs::prelude::*;
use rust_decimal::Decimal;
use sea_orm::{sea_query::OnConflict, DatabaseTransaction, Set};

use super::_entities::{
    lab_results, lifting_sets, sleep_entries, water_entries, weekly_workout_templates as routines,
    workouts,
};
use super::users;
use crate::dtos::tracker::*;

pub fn invalid(message: &str) -> Error {
    http_error(axum::http::StatusCode::UNPROCESSABLE_ENTITY, message)
}

pub fn http_error(status: axum::http::StatusCode, message: &str) -> Error {
    Error::CustomError(status, loco_rs::controller::ErrorDetail::new(message, ""))
}

pub fn stamp(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Micros, true)
}

pub fn stored_time(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|time| time.with_timezone(&Utc))
        .map_err(Error::wrap)
}

pub fn local_day(time: DateTime<Utc>) -> NaiveDate {
    time.with_timezone(&Sao_Paulo).date_naive()
}

pub fn valid_date(value: &str, message: &str) -> Result<NaiveDate> {
    let day = value.parse::<NaiveDate>().map_err(|_| invalid(message))?;
    if value.len() != 10
        || value.starts_with("0000")
        || day.to_string() != value
        || day > local_day(Utc::now())
    {
        return Err(invalid(message));
    }
    Ok(day)
}

pub fn decimal(value: &str, message: &str) -> Result<Decimal> {
    let value = value.trim().replace(',', ".");
    if !value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'+'))
    {
        return Err(invalid(message));
    }
    value
        .parse::<Decimal>()
        .map(|value| value.normalize())
        .map_err(|_| invalid(message))
}

pub fn clean(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn day_start(day: NaiveDate) -> Result<String> {
    // São Paulo used to skip local midnight when daylight saving time began.
    let midnight = day.and_hms_opt(0, 0, 0).ok_or(Error::NotFound)?;
    let first = Sao_Paulo
        .from_local_datetime(&midnight)
        .earliest()
        .or_else(|| {
            Sao_Paulo
                .from_local_datetime(&(midnight + chrono::Duration::hours(1)))
                .earliest()
        })
        .ok_or(Error::NotFound)?;
    Ok(stamp(first.with_timezone(&Utc)))
}

impl users::Model {
    pub async fn today(&self, db: &DatabaseConnection) -> Result<Today> {
        let day = local_day(Utc::now());
        let start = day_start(day)?;
        let end = day_start(day.succ_opt().ok_or(Error::NotFound)?)?;
        let water_ml = water_entries::Entity::find()
            .filter(water_entries::Column::UserId.eq(self.id))
            .filter(water_entries::Column::CreatedAt.gte(&start))
            .filter(water_entries::Column::CreatedAt.lt(&end))
            .all(db)
            .await?
            .iter()
            .map(|entry| entry.milliliters)
            .sum();
        let sleep_minutes = sleep_entries::Entity::find()
            .filter(sleep_entries::Column::UserId.eq(self.id))
            .filter(sleep_entries::Column::Day.eq(day.to_string()))
            .one(db)
            .await?
            .map(|entry| entry.minutes);
        let workouts = workouts::Model::owned(self.id)
            .filter(workouts::Column::StartedAt.gte(&start))
            .filter(workouts::Column::StartedAt.lt(&end))
            .order_by_desc(workouts::Column::StartedAt)
            .all(db)
            .await?
            .into_iter()
            .map(Workout::try_from)
            .collect::<Result<Vec<_>>>()?;
        let active = workouts::Model::open(db, self.id)
            .await?
            .map(Workout::try_from)
            .transpose()?;
        let (estimate_ml, underage) = self.hydration_estimate(day);
        Ok(Today {
            day: day.to_string(),
            water_ml,
            sleep_minutes,
            workouts,
            active,
            estimate_ml,
            underage,
        })
    }

    pub async fn add_water(&self, db: &DatabaseConnection, input: WaterInput) -> Result<()> {
        if input.milliliters <= 0 || input.milliliters > i64::from(i32::MAX) {
            return Err(invalid("Informe um volume positivo em ml."));
        }
        let now = stamp(Utc::now());
        water_entries::ActiveModel {
            user_id: Set(self.id),
            milliliters: Set(input.milliliters),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }

    pub async fn register_sleep(&self, db: &DatabaseConnection, input: SleepInput) -> Result<()> {
        if !(0..=24).contains(&input.hours)
            || !(0..=59).contains(&input.minutes)
            || (input.hours == 24 && input.minutes != 0)
        {
            return Err(invalid("Confira as horas e os minutos de sono."));
        }
        let now = Utc::now();
        let day = local_day(now).to_string();
        let now = stamp(now);
        sleep_entries::Entity::insert(sleep_entries::ActiveModel {
            user_id: Set(self.id),
            day: Set(day),
            minutes: Set(i64::from(input.hours * 60 + input.minutes)),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        })
        .on_conflict(
            OnConflict::columns([sleep_entries::Column::UserId, sleep_entries::Column::Day])
                .update_columns([
                    sleep_entries::Column::Minutes,
                    sleep_entries::Column::UpdatedAt,
                ])
                .to_owned(),
        )
        .exec(db)
        .await?;
        Ok(())
    }

    pub async fn routines(&self, db: &DatabaseConnection) -> Result<Vec<Routine>> {
        routines::Entity::find()
            .filter(routines::Column::UserId.eq(self.id))
            .all(db)
            .await?
            .into_iter()
            .map(|row| {
                Ok(Routine {
                    weekday: i32::try_from(row.weekday).map_err(Error::wrap)?,
                    exercise_names: serde_json::from_str(&row.exercise_names)?,
                })
            })
            .collect()
    }

    pub async fn save_routine(
        &self,
        db: &DatabaseConnection,
        weekday: i32,
        input: RoutineInput,
    ) -> Result<Routine> {
        let names: Vec<String> = input
            .exercises
            .lines()
            .map(clean)
            .filter(|s| !s.is_empty())
            .collect();
        if names.is_empty() {
            return Err(invalid("Adicione pelo menos um exercício."));
        }
        if names.iter().any(|name| name.chars().count() > 100) {
            return Err(invalid(
                "Cada exercício deve ter um nome de até 100 caracteres.",
            ));
        }
        let mut seen = HashSet::new();
        if names.iter().any(|name| !seen.insert(name.to_lowercase())) {
            return Err(invalid(
                "Use cada nome de exercício uma única vez na ficha.",
            ));
        }
        let now = stamp(Utc::now());
        routines::Entity::insert(routines::ActiveModel {
            user_id: Set(self.id),
            weekday: Set(i64::from(weekday)),
            exercise_names: Set(serde_json::to_string(&names)?),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        })
        .on_conflict(
            OnConflict::columns([routines::Column::UserId, routines::Column::Weekday])
                .update_columns([routines::Column::ExerciseNames, routines::Column::UpdatedAt])
                .to_owned(),
        )
        .exec(db)
        .await?;
        Ok(Routine {
            weekday,
            exercise_names: names,
        })
    }

    pub async fn remove_routine(&self, db: &DatabaseConnection, weekday: i32) -> Result<()> {
        routines::Entity::delete_many()
            .filter(routines::Column::UserId.eq(self.id))
            .filter(routines::Column::Weekday.eq(weekday))
            .exec(db)
            .await?;
        Ok(())
    }

    pub async fn labs(&self, db: &DatabaseConnection) -> Result<Vec<LabResult>> {
        Ok(lab_results::Entity::find()
            .filter(lab_results::Column::UserId.eq(self.id))
            .order_by_desc(lab_results::Column::MeasuredOn)
            .order_by_desc(lab_results::Column::Id)
            .all(db)
            .await?
            .into_iter()
            .map(|row| LabResult {
                indicator: row.indicator,
                unit: row.unit,
                value: row.value,
                measured_on: row.measured_on,
            })
            .collect())
    }

    pub async fn add_lab(&self, db: &DatabaseConnection, input: LabResult) -> Result<LabResult> {
        let message = "Confira o indicador, a unidade, o valor e a data da coleta.";
        let indicator = clean(&input.indicator);
        let unit = clean(&input.unit);
        if [&indicator, &unit]
            .iter()
            .any(|value| value.is_empty() || value.chars().count() > 100)
        {
            return Err(invalid(message));
        }
        let value = decimal(&input.value, message)?.to_string();
        let measured_on = valid_date(&input.measured_on, message)?.to_string();
        let now = stamp(Utc::now());
        lab_results::ActiveModel {
            user_id: Set(self.id),
            indicator: Set(indicator.clone()),
            unit: Set(unit.clone()),
            value: Set(value.clone()),
            measured_on: Set(measured_on.clone()),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(LabResult {
            indicator,
            unit,
            value,
            measured_on,
        })
    }

    pub async fn progress(&self, db: &DatabaseConnection) -> Result<Progress> {
        let mut water = BTreeMap::new();
        for entry in water_entries::Entity::find()
            .filter(water_entries::Column::UserId.eq(self.id))
            .all(db)
            .await?
        {
            let day = local_day(stored_time(&entry.created_at)?);
            *water.entry(day).or_insert(0) += entry.milliliters;
        }
        let sessions = workouts::Model::owned(self.id)
            .filter(workouts::Column::Kind.eq("strength"))
            .filter(workouts::Column::FinishedAt.is_not_null())
            .order_by_asc(workouts::Column::StartedAt)
            .order_by_asc(workouts::Column::Id)
            .find_with_related(lifting_sets::Entity)
            .all(db)
            .await?;
        let mut groups: Vec<ExerciseGroup> = Vec::new();
        let mut indexes = std::collections::HashMap::new();
        for (workout, mut sets) in sessions {
            let day = local_day(stored_time(&workout.started_at)?);
            sets.sort_by_key(|set| set.id);
            for set in sets {
                let index = *indexes
                    .entry(set.exercise.to_lowercase())
                    .or_insert_with(|| {
                        groups.push(ExerciseGroup {
                            name: set.exercise,
                            count: 0,
                            days: BTreeMap::new(),
                        });
                        groups.len() - 1
                    });
                let group = &mut groups[index];
                let load = set.weight.parse::<Decimal>().map_err(Error::wrap)?;
                group.count += 1;
                group
                    .days
                    .entry(day)
                    .and_modify(|max| *max = (*max).max(load))
                    .or_insert(load);
            }
        }
        groups.sort_by_key(|group| std::cmp::Reverse(group.count));
        Ok(Progress {
            water: water
                .into_iter()
                .map(|(day, milliliters)| WaterPoint {
                    day: day.to_string(),
                    milliliters,
                })
                .collect(),
            exercises: groups
                .into_iter()
                .map(|group| ExerciseHistory {
                    name: group.name,
                    days: group
                        .days
                        .into_iter()
                        .map(|(day, weight)| LoadPoint {
                            day: day.to_string(),
                            weight: weight.to_string(),
                        })
                        .collect(),
                })
                .collect(),
        })
    }
}

struct ExerciseGroup {
    name: String,
    count: usize,
    days: BTreeMap<NaiveDate, Decimal>,
}

pub async fn routine_snapshot(
    db: &DatabaseTransaction,
    user_id: i64,
    weekday: u32,
) -> Result<String> {
    Ok(routines::Entity::find()
        .filter(routines::Column::UserId.eq(user_id))
        .filter(routines::Column::Weekday.eq(weekday))
        .one(db)
        .await?
        .map_or_else(|| "[]".into(), |row| row.exercise_names))
}
