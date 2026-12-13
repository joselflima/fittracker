#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;
pub mod tracking;
pub mod users;
pub mod workouts;

impl sea_orm::ActiveModelBehavior for _entities::lab_results::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::lifting_sets::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::sleep_entries::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::users::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::water_entries::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::weekly_workout_templates::ActiveModel {}
impl sea_orm::ActiveModelBehavior for _entities::workouts::ActiveModel {}
