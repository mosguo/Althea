use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;
use sqlx::Row;

use crate::state::AppState;
use althea_services::governance::GovernanceService;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: String,
    environment: String,
    demo_mode: bool,
    database: ComponentStatus,
    scheduler: SchedulerComponentStatus,
}

#[derive(Serialize)]
struct ReadinessResponse {
    status: &'static str,
    database: &'static str,
    scheduler: &'static str,
}

#[derive(Serialize)]
struct ComponentStatus {
    status: &'static str,
}

#[derive(Serialize)]
struct SchedulerComponentStatus {
    status: &'static str,
    queue_name: String,
    is_paused: bool,
    due_schedule_count: i32,
    queue_depth: i32,
}

#[derive(Serialize)]
struct VersionResponse {
    service: String,
    version: &'static str,
    environment: String,
}

#[derive(Serialize)]
struct RuntimeResponse {
    service: String,
    environment: String,
    host: String,
    port: u16,
    demo_mode: bool,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/auth", crate::routes::auth::router())
        .nest("/connectors", crate::routes::connectors::router())
        .nest("/governance", crate::routes::governance::router())
        .nest("/queue", crate::routes::jobs::router())
        .merge(crate::routes::assistants::router())
        .merge(crate::routes::conversation::router())
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .route("/runtime", get(runtime))
        .route("/version", get(version))
}

async fn health(State(state): State<AppState>) -> Result<Json<HealthResponse>, StatusCode> {
    let db_ok = sqlx::query("select 1 as value")
        .fetch_one(&state.db)
        .await
        .map(|row| row.get::<i32, _>("value") == 1)
        .unwrap_or(false);

    let scheduler_service = GovernanceService::new(state.db.clone());
    let scheduler = scheduler_service
        .scheduler_status("default", &state.config)
        .await
        .ok();

    if db_ok {
        Ok(Json(HealthResponse {
            status: "ok",
            service: state.config.app_name.clone(),
            environment: state.config.app_env.clone(),
            demo_mode: state.config.demo_mode,
            database: ComponentStatus { status: "up" },
            scheduler: SchedulerComponentStatus {
                status: if scheduler.is_some() {
                    "up"
                } else {
                    "degraded"
                },
                queue_name: scheduler
                    .as_ref()
                    .map(|value| value.queue_name.clone())
                    .unwrap_or_else(|| "default".to_owned()),
                is_paused: scheduler
                    .as_ref()
                    .map(|value| value.is_paused)
                    .unwrap_or(false),
                due_schedule_count: scheduler
                    .as_ref()
                    .map(|value| value.due_schedule_count)
                    .unwrap_or_default(),
                queue_depth: scheduler
                    .as_ref()
                    .map(|value| value.queue_depth)
                    .unwrap_or_default(),
            },
        }))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

async fn readiness(State(state): State<AppState>) -> Result<Json<ReadinessResponse>, StatusCode> {
    let db_ok = sqlx::query("select 1 as value")
        .fetch_one(&state.db)
        .await
        .map(|row| row.get::<i32, _>("value") == 1)
        .unwrap_or(false);
    let scheduler_ok = GovernanceService::new(state.db.clone())
        .scheduler_status("default", &state.config)
        .await
        .is_ok();

    if db_ok && scheduler_ok {
        Ok(Json(ReadinessResponse {
            status: "ready",
            database: "up",
            scheduler: "up",
        }))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

async fn runtime(State(state): State<AppState>) -> Json<RuntimeResponse> {
    Json(RuntimeResponse {
        service: state.config.app_name.clone(),
        environment: state.config.app_env.clone(),
        host: state.config.host.clone(),
        port: state.config.port,
        demo_mode: state.config.demo_mode,
    })
}

async fn version(State(state): State<AppState>) -> Json<VersionResponse> {
    Json(VersionResponse {
        service: state.config.app_name.clone(),
        version: env!("CARGO_PKG_VERSION"),
        environment: state.config.app_env.clone(),
    })
}
