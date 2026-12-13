use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::Request,
    http::{
        header::{CACHE_CONTROL, ORIGIN},
        HeaderValue, Method, StatusCode,
    },
    middleware::Next,
};
use loco_rs::prelude::*;

use crate::dtos::tracker::*;
use crate::models::{
    tracking::http_error,
    users,
    workouts::{self, WorkoutAction},
};

type User = CurrentUser<users::Model>;

#[derive(serde::Deserialize)]
struct Settings {
    allowed_origins: String,
}

pub async fn protect_api(State(ctx): State<AppContext>, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if !path.starts_with("/api/") {
        return next.run(request).await;
    }

    let read_only = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    let mut response = if !read_only && !is_trusted_origin(&ctx, &request) {
        (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "message": "Origem da solicitação inválida." })),
        )
            .into_response()
    } else {
        next.run(request).await
    };
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn is_trusted_origin(ctx: &AppContext, request: &Request) -> bool {
    let Some(origin) = request
        .headers()
        .get(ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    ctx.config.settings::<Settings>().is_ok_and(|settings| {
        settings
            .allowed_origins
            .split(',')
            .any(|allowed| allowed.trim() == origin)
    })
}

#[derive(Default)]
struct LoginAttempts {
    by_email: HashMap<String, (Instant, u8)>,
}

static ATTEMPTS: LazyLock<Mutex<LoginAttempts>> = LazyLock::new(Mutex::default);

fn check_login_attempt(email: &str) -> Result<()> {
    let mut attempts = ATTEMPTS.lock().map_err(|_| Error::InternalServerError)?;
    attempts
        .by_email
        .retain(|_, (started, _)| started.elapsed() < Duration::from_secs(180));
    let limited = http_error(
        StatusCode::TOO_MANY_REQUESTS,
        "Aguarde alguns minutos para tentar novamente.",
    );
    if attempts.by_email.len() >= 4096 && !attempts.by_email.contains_key(email) {
        return Err(limited);
    }
    let (_, count) = attempts
        .by_email
        .entry(email.into())
        .or_insert((Instant::now(), 0));
    if *count >= 10 {
        return Err(limited);
    }
    *count += 1;
    Ok(())
}

async fn sign_in(
    State(ctx): State<AppContext>,
    session: Session,
    Json(input): Json<Credentials>,
) -> Result<Response> {
    let email = input.email.trim().to_lowercase();
    let rejected = || {
        http_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Confira seu e-mail e sua senha.",
        )
    };
    if email.len() > 254 || input.password.len() > 4096 {
        return Err(rejected());
    }
    check_login_attempt(&email)?;
    let Some(user) = users::Model::by_email(&ctx.db, &email).await? else {
        return Err(rejected());
    };
    if !user.verify(input.password).await? {
        return Err(rejected());
    }

    let session = session.renew().set_user_id(user.id.to_string());
    Ok((session, Json(Account { email: user.email })).into_response())
}

async fn sign_out(session: Session) -> Response {
    (session.clear(), StatusCode::NO_CONTENT).into_response()
}

async fn current(CurrentUser(user): User) -> Result<Response> {
    format::json(Account { email: user.email })
}

async fn up(State(ctx): State<AppContext>) -> Result<Response> {
    ctx.db.ping().await?;
    format::json(serde_json::json!({ "ok": true }))
}

async fn today(State(ctx): State<AppContext>, CurrentUser(user): User) -> Result<Response> {
    format::json(user.today(&ctx.db).await?)
}

async fn profile(CurrentUser(user): User) -> Result<Response> {
    format::json(user.profile())
}

async fn update_profile(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Json(input): Json<Profile>,
) -> Result<Response> {
    format::json(user.update_profile(&ctx.db, input).await?)
}

async fn add_water(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Json(input): Json<WaterInput>,
) -> Result<Response> {
    user.add_water(&ctx.db, input).await?;
    format::json(user.today(&ctx.db).await?)
}

async fn sleep(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Json(input): Json<SleepInput>,
) -> Result<Response> {
    user.register_sleep(&ctx.db, input).await?;
    format::json(user.today(&ctx.db).await?)
}

async fn workout_list(State(ctx): State<AppContext>, CurrentUser(user): User) -> Result<Response> {
    format::json(workouts::Model::list(&ctx.db, user.id).await?)
}

async fn start(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Json(input): Json<StartWorkout>,
) -> Result<Response> {
    format::json(workouts::Model::start(&ctx.db, user.id, input.kind).await?)
}

async fn workout(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
) -> Result<Response> {
    format::json(workouts::Model::details(&ctx.db, user.id, id).await?)
}

async fn pause(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
) -> Result<Response> {
    format::json(workouts::Model::transition(&ctx.db, user.id, id, WorkoutAction::Pause).await?)
}

async fn resume(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
) -> Result<Response> {
    format::json(workouts::Model::transition(&ctx.db, user.id, id, WorkoutAction::Resume).await?)
}

async fn finish(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
    Json(input): Json<FinishWorkout>,
) -> Result<Response> {
    format::json(
        workouts::Model::transition(&ctx.db, user.id, id, WorkoutAction::Finish(input)).await?,
    )
}

async fn cancel(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    workouts::Model::cancel(&ctx.db, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_set(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(id): Path<i64>,
    Json(input): Json<LiftingSet>,
) -> Result<Response> {
    format::json(workouts::Model::add_set(&ctx.db, user.id, id, input).await?)
}

async fn routines(State(ctx): State<AppContext>, CurrentUser(user): User) -> Result<Response> {
    format::json(user.routines(&ctx.db).await?)
}

fn check_weekday(weekday: i32) -> Result<()> {
    if !(0..=6).contains(&weekday) {
        return Err(Error::NotFound);
    }
    Ok(())
}

async fn save_routine(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(weekday): Path<i32>,
    Json(input): Json<RoutineInput>,
) -> Result<Response> {
    check_weekday(weekday)?;
    format::json(user.save_routine(&ctx.db, weekday, input).await?)
}

async fn remove_routine(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Path(weekday): Path<i32>,
) -> Result<StatusCode> {
    check_weekday(weekday)?;
    user.remove_routine(&ctx.db, weekday).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn labs(State(ctx): State<AppContext>, CurrentUser(user): User) -> Result<Response> {
    format::json(user.labs(&ctx.db).await?)
}

async fn add_lab(
    State(ctx): State<AppContext>,
    CurrentUser(user): User,
    Json(input): Json<LabResult>,
) -> Result<Response> {
    format::json(user.add_lab(&ctx.db, input).await?)
}

async fn progress(State(ctx): State<AppContext>, CurrentUser(user): User) -> Result<Response> {
    format::json(user.progress(&ctx.db).await?)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/up", get(up))
        .add("/api/session", get(current).post(sign_in).delete(sign_out))
        .add("/api/today", get(today))
        .add("/api/profile", get(profile).patch(update_profile))
        .add("/api/water", post(add_water))
        .add("/api/sleep", post(sleep))
        .add("/api/workouts", get(workout_list).post(start))
        .add("/api/workouts/{id}", get(workout).delete(cancel))
        .add("/api/workouts/{id}/pause", patch(pause))
        .add("/api/workouts/{id}/resume", patch(resume))
        .add("/api/workouts/{id}/finish", patch(finish))
        .add("/api/workouts/{id}/sets", post(add_set))
        .add("/api/routines", get(routines))
        .add(
            "/api/routines/{weekday}",
            put(save_routine).delete(remove_routine),
        )
        .add("/api/labs", get(labs).post(add_lab))
        .add("/api/progress", get(progress))
}
