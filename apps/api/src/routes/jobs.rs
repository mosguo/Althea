use althea_core::{
    dto::{CreateScheduleInput, EnqueueJobInput, UpdateQueueSettingsInput},
    error::AppError,
};
use althea_services::jobs::JobService;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dashboard/{queue_name}", get(get_queue_dashboard))
        .route("/jobs", get(list_jobs).post(enqueue_job))
        .route("/jobs/{job_id}", get(get_job_relations))
        .route("/jobs/process-next", post(process_next_job))
        .route("/jobs/requeue-failed", post(requeue_failed_jobs))
        .route("/jobs/{job_id}/requeue", post(requeue_job))
        .route("/dead-letter", get(list_dead_letter_jobs))
        .route("/schedules", get(list_schedules).post(create_schedule))
        .route("/schedules/poll-due", post(poll_due_schedules))
        .route(
            "/settings/{queue_name}",
            get(get_queue_settings).patch(update_queue_settings),
        )
}

#[derive(Debug, Deserialize)]
struct QueueQuery {
    queue_name: Option<String>,
    limit: Option<i64>,
}

async fn list_jobs(
    State(state): State<AppState>,
    Query(query): Query<QueueQuery>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service
            .list_recent(
                query.queue_name.as_deref().unwrap_or("default"),
                query.limit.unwrap_or(20),
            )
            .await?,
    ))
}

async fn get_queue_dashboard(
    State(state): State<AppState>,
    Path(queue_name): Path<String>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service.dashboard(&queue_name, Some(&state.config)).await?,
    ))
}

async fn enqueue_job(
    State(state): State<AppState>,
    Json(input): Json<EnqueueJobInput>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok((StatusCode::CREATED, Json(service.enqueue(input).await?)))
}

#[derive(Debug, Deserialize)]
struct ProcessNextBody {
    queue_name: Option<String>,
}

async fn process_next_job(
    State(state): State<AppState>,
    body: Option<Json<ProcessNextBody>>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone())
        .with_runtime(state.config.clone(), state.http_client.clone());
    let queue_name = body
        .as_ref()
        .and_then(|payload| payload.queue_name.as_deref())
        .unwrap_or("default");
    Ok(Json(service.process_next(queue_name).await?))
}

#[derive(Debug, Deserialize)]
struct RequeueFailedBody {
    queue_name: Option<String>,
}

async fn requeue_failed_jobs(
    State(state): State<AppState>,
    body: Option<Json<RequeueFailedBody>>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    let queue_name = body
        .as_ref()
        .and_then(|payload| payload.queue_name.as_deref())
        .unwrap_or("default");
    Ok(Json(service.requeue_failed(queue_name).await?))
}

async fn requeue_job(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let job_id = Uuid::parse_str(&job_id)
        .map_err(|_| QueueRouteError::new(StatusCode::BAD_REQUEST, "invalid job id"))?;
    let service = JobService::new(state.db.clone());
    Ok(Json(service.requeue(job_id).await?))
}

async fn get_job_relations(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let job_id = Uuid::parse_str(&job_id)
        .map_err(|_| QueueRouteError::new(StatusCode::BAD_REQUEST, "invalid job id"))?;
    let service = JobService::new(state.db.clone());
    let Some(relations) = service.job_relations(job_id).await? else {
        return Err(QueueRouteError::new(StatusCode::NOT_FOUND, "job not found"));
    };
    Ok(Json(relations))
}

async fn get_queue_settings(
    State(state): State<AppState>,
    Path(queue_name): Path<String>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service
            .get_queue_settings(&queue_name, Some(&state.config))
            .await?,
    ))
}

async fn update_queue_settings(
    State(state): State<AppState>,
    Path(queue_name): Path<String>,
    Json(input): Json<UpdateQueueSettingsInput>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service.update_queue_settings(&queue_name, input).await?,
    ))
}

async fn list_dead_letter_jobs(
    State(state): State<AppState>,
    Query(query): Query<QueueQuery>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service
            .list_dead_letter(
                query.queue_name.as_deref().unwrap_or("default"),
                query.limit.unwrap_or(20),
            )
            .await?,
    ))
}

async fn create_schedule(
    State(state): State<AppState>,
    Json(input): Json<CreateScheduleInput>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok((
        StatusCode::CREATED,
        Json(service.create_schedule(input).await?),
    ))
}

async fn list_schedules(
    State(state): State<AppState>,
    Query(query): Query<QueueQuery>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service.list_schedules(query.limit.unwrap_or(20)).await?,
    ))
}

#[derive(Debug, Deserialize)]
struct PollDueSchedulesBody {
    limit: Option<i64>,
}

async fn poll_due_schedules(
    State(state): State<AppState>,
    body: Option<Json<PollDueSchedulesBody>>,
) -> Result<impl IntoResponse, QueueRouteError> {
    let service = JobService::new(state.db.clone());
    Ok(Json(
        service
            .poll_due_schedules(
                body.as_ref()
                    .and_then(|payload| payload.limit)
                    .unwrap_or(20),
            )
            .await?,
    ))
}

#[derive(Debug)]
struct QueueRouteError {
    status: StatusCode,
    message: String,
}

impl QueueRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for QueueRouteError {
    fn from(value: AppError) -> Self {
        match value {
            AppError::NotFound(message) => Self::new(StatusCode::NOT_FOUND, message),
            AppError::Validation(message) => Self::new(StatusCode::BAD_REQUEST, message),
            AppError::Conflict(message) => Self::new(StatusCode::CONFLICT, message),
            AppError::Infrastructure(message) => {
                Self::new(StatusCode::INTERNAL_SERVER_ERROR, &message)
            }
        }
    }
}

impl IntoResponse for QueueRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
