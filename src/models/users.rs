use async_trait::async_trait;
use loco_rs::{auth::session::SessionUser, prelude::*};
use sea_orm::Set;

use crate::dtos::tracker::Profile;
use crate::models::tracking::{decimal, invalid, stamp, valid_date};

pub use super::_entities::users::{ActiveModel, Column, Entity, Model};

#[async_trait]
impl SessionUser for Model {
    async fn find_by_session_id(ctx: &AppContext, id: &str) -> Result<Option<Self>> {
        let Ok(id) = id.parse::<i64>() else {
            return Ok(None);
        };
        Ok(Entity::find_by_id(id).one(&ctx.db).await?)
    }
}

impl Model {
    pub async fn by_email(db: &DatabaseConnection, email: &str) -> Result<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Email.eq(normalize_email(email)))
            .one(db)
            .await?)
    }

    pub async fn verify(&self, password: String) -> Result<bool> {
        let digest = self.password_digest.clone();
        tokio::task::spawn_blocking(move || {
            if digest.starts_with("$2") {
                bcrypt::verify(password, &digest).unwrap_or(false)
            } else {
                loco_rs::hash::verify_password(&password, &digest)
            }
        })
        .await
        .map_err(Error::wrap)
    }

    pub fn profile(&self) -> Profile {
        Profile {
            display_name: self.display_name.clone(),
            birth_date: self.birth_date.clone(),
            weight_kg: self.weight_kg.clone(),
            height_cm: self.height_cm.clone(),
        }
    }

    pub async fn create(db: &DatabaseConnection, email: &str, password: &str) -> Result<Self> {
        let email = normalize_email(email);
        if !validator::ValidateEmail::validate_email(&email) || password.chars().count() < 12 {
            return Err(invalid(
                "Informe um e-mail válido e uma senha de pelo menos 12 caracteres.",
            ));
        }
        let now = stamp(chrono::Utc::now());
        Ok(ActiveModel {
            email: Set(email),
            password_digest: Set(loco_rs::hash::hash_password(password)?),
            created_at: Set(now.clone()),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }

    pub async fn update_profile(self, db: &DatabaseConnection, input: Profile) -> Result<Profile> {
        let birth_date = nonblank(input.birth_date)
            .map(|value| {
                valid_date(&value, "Informe uma data de nascimento válida até hoje.")
                    .map(|day| day.to_string())
            })
            .transpose()?;
        let weight_kg = measure(input.weight_kg, "Informe um peso positivo.")?;
        let height_cm = measure(input.height_cm, "Informe uma altura positiva.")?;
        let mut user = self.into_active_model();
        user.display_name = Set(nonblank(input.display_name));
        user.birth_date = Set(birth_date);
        user.weight_kg = Set(weight_kg);
        user.height_cm = Set(height_cm);
        user.updated_at = Set(stamp(chrono::Utc::now()));
        Ok(user.update(db).await?.profile())
    }

    pub fn hydration_estimate(&self, today: chrono::NaiveDate) -> (Option<i32>, bool) {
        use chrono::Months;
        use rust_decimal::{prelude::ToPrimitive, Decimal, RoundingStrategy};

        const REFERENCE: [(u32, i32, i32, i32); 5] = [
            (65, 30, 1310, 680),
            (51, 30, 1230, 740),
            (25, 35, 1410, 860),
            (19, 35, 1470, 890),
            (18, 40, 1530, 920),
        ];
        let Some(birthday) = self
            .birth_date
            .as_deref()
            .and_then(|date| date.parse::<chrono::NaiveDate>().ok())
        else {
            return (None, false);
        };
        let age_group = REFERENCE.iter().find(|(years, _, _, _)| {
            today
                .checked_sub_months(Months::new(years * 12))
                .is_some_and(|cutoff| birthday <= cutoff)
        });
        let Some((_, ml, drinks, food)) = age_group.copied() else {
            return (None, true);
        };
        let estimate = self
            .weight_kg
            .as_deref()
            .and_then(|weight| weight.parse::<Decimal>().ok())
            .and_then(|weight| weight.checked_mul(Decimal::from(ml * drinks)))
            .map(|volume| volume / Decimal::from((drinks + food) * 50))
            .and_then(|units| {
                units
                    .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
                    .to_i32()
            })
            .and_then(|units| units.checked_mul(50));
        (estimate, false)
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn nonblank(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn measure(value: Option<String>, message: &str) -> Result<Option<String>> {
    nonblank(value)
        .map(|value| {
            let value = decimal(&value, message)?;
            if value <= rust_decimal::Decimal::ZERO {
                return Err(invalid(message));
            }
            Ok(value.to_string())
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hydration_changes_at_the_local_birthday_and_uses_current_weight() {
        let mut user = Model {
            id: 1,
            email: String::new(),
            password_digest: String::new(),
            display_name: None,
            birth_date: Some("2000-11-25".into()),
            weight_kg: Some("70".into()),
            height_cm: None,
            created_at: String::new(),
            updated_at: String::new(),
        };
        assert_eq!(
            user.hydration_estimate("2018-11-24".parse().unwrap()),
            (None, true)
        );
        assert_eq!(
            user.hydration_estimate("2018-11-25".parse().unwrap()),
            (Some(1750), false)
        );
        user.weight_kg = Some("80".into());
        assert_eq!(
            user.hydration_estimate("2018-11-25".parse().unwrap()),
            (Some(2000), false)
        );
    }
}
