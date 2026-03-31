use althea_core::{
    dto::{CreateApprovalInput, DecideApprovalInput},
    error::AppError,
};
use althea_services::{governance::GovernanceService, identity::IdentityService};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, patch},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{routes::auth::extract_session_token, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/scheduler", get(get_scheduler_status))
        .route("/admin-summary", get(get_admin_summary))
        .route("/audit-logs", get(list_audit_logs))
        .route("/approvals", get(list_approvals).post(create_approval))
        .route("/approvals/{approval_id}", patch(decide_approval))
}

#[derive(Debug, Deserialize)]
struct SchedulerQuery {
    queue_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApprovalQuery {
    status: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct AuditLogQuery {
    limit: Option<i64>,
}

async fn get_scheduler_status(
    State(state): State<AppState>,
    Query(query): Query<SchedulerQuery>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let service = GovernanceService::new(state.db.clone());
    Ok(Json(
        service
            .scheduler_status(
                query.queue_name.as_deref().unwrap_or("default"),
                &state.config,
            )
            .await?,
    ))
}

async fn list_approvals(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ApprovalQuery>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let context = require_auth_context(&state, &headers).await?;
    let organization_id = context.organization_id.ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::BAD_REQUEST, "missing organization context")
    })?;
    let service = GovernanceService::new(state.db.clone());
    Ok(Json(
        service
            .list_approvals(
                organization_id,
                query.status.as_deref(),
                query.limit.unwrap_or(20),
            )
            .await?,
    ))
}

async fn list_audit_logs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuditLogQuery>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let context = require_auth_context(&state, &headers).await?;
    let organization_id = context.organization_id.ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::BAD_REQUEST, "missing organization context")
    })?;
    let service = GovernanceService::new(state.db.clone());
    Ok(Json(
        service
            .list_audit_logs(organization_id, query.limit.unwrap_or(20))
            .await?,
    ))
}

async fn get_admin_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SchedulerQuery>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let context = require_auth_context(&state, &headers).await?;
    let organization_id = context.organization_id.ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::BAD_REQUEST, "missing organization context")
    })?;
    let service = GovernanceService::new(state.db.clone());
    Ok(Json(
        service
            .admin_summary(
                organization_id,
                query.queue_name.as_deref().unwrap_or("default"),
                &state.config,
            )
            .await?,
    ))
}

async fn create_approval(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateApprovalInput>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let context = require_auth_context(&state, &headers).await?;
    let organization_id = context.organization_id.ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::BAD_REQUEST, "missing organization context")
    })?;
    let service = GovernanceService::new(state.db.clone());
    Ok((
        StatusCode::CREATED,
        Json(
            service
                .create_approval(organization_id, context.user_id, input)
                .await?,
        ),
    ))
}

async fn decide_approval(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(approval_id): Path<String>,
    Json(input): Json<DecideApprovalInput>,
) -> Result<impl IntoResponse, GovernanceRouteError> {
    let context = require_auth_context(&state, &headers).await?;
    let organization_id = context.organization_id.ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::BAD_REQUEST, "missing organization context")
    })?;
    let approval_id = Uuid::parse_str(&approval_id)
        .map_err(|_| GovernanceRouteError::new(StatusCode::BAD_REQUEST, "invalid approval id"))?;
    let service = GovernanceService::new(state.db.clone());
    Ok(Json(
        service
            .decide_approval(organization_id, context.user_id, approval_id, input)
            .await?,
    ))
}

async fn require_auth_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<althea_core::dto::AuthContextDto, GovernanceRouteError> {
    let token = extract_session_token(&state.config, headers).ok_or_else(|| {
        GovernanceRouteError::new(StatusCode::UNAUTHORIZED, "missing session token")
    })?;
    let service = IdentityService::new(state.db.clone());
    service
        .get_auth_context_from_token(&state.config, &token)
        .await?
        .ok_or_else(|| GovernanceRouteError::new(StatusCode::UNAUTHORIZED, "session is not valid"))
}

#[derive(Debug)]
struct GovernanceRouteError {
    status: StatusCode,
    message: String,
}

impl GovernanceRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for GovernanceRouteError {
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

impl IntoResponse for GovernanceRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
