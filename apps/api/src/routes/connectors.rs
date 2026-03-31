use althea_core::{dto::ConnectorAuthorizeInput, error::AppError};
use althea_services::{connectors::ConnectorService, identity::IdentityService};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::LOCATION},
    response::IntoResponse,
    routing::{get, patch, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{routes::auth::extract_session_token, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/providers", get(list_providers))
        .route("/", get(list_accounts))
        .route("/notifications", get(list_notifications))
        .route("/tasks/latest", get(latest_task_snapshot))
        .route("/briefing/latest", get(latest_briefing_snapshot))
        .route("/authorize", post(begin_authorization))
        .route("/callback/{provider}", get(callback))
        .route("/{connector_account_id}/sync", post(sync_account))
        .route("/{connector_account_id}/revoke", patch(revoke_account))
}

async fn list_providers(State(state): State<AppState>) -> impl IntoResponse {
    let service = ConnectorService::new(state.db.clone());
    Json(service.list_providers(&state.config))
}

async fn list_accounts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(service.list_accounts(auth_context.user_id).await?))
}

#[derive(Debug, Serialize)]
struct ConnectorAuthorizationUrlResponse {
    authorization_url: String,
}

async fn begin_authorization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ConnectorAuthorizeInput>,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConnectorService::new(state.db.clone());
    let url = service.build_authorization_url(
        &state.config,
        &input.provider,
        auth_context.user_id,
        auth_context.organization_id,
        &input.redirect_uri,
    )?;
    Ok(Json(ConnectorAuthorizationUrlResponse {
        authorization_url: url,
    }))
}

#[derive(Debug, Deserialize)]
struct ConnectorCallbackQuery {
    code: String,
    state: String,
}

async fn callback(
    State(state): State<AppState>,
    Path(provider): Path<String>,
    Query(query): Query<ConnectorCallbackQuery>,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let service = ConnectorService::new(state.db.clone());
    let result = service
        .complete_callback(
            &state.config,
            &state.http_client,
            &provider,
            &query.code,
            &query.state,
        )
        .await?;

    let redirect_target = format!(
        "{}?connector_provider={}&connector_status=connected&connector_account_id={}",
        result.frontend_redirect, result.account.provider, result.account.id
    );
    let mut headers = HeaderMap::new();
    headers.insert(
        LOCATION,
        HeaderValue::from_str(&redirect_target).map_err(|_| {
            ConnectorRouteError::new(StatusCode::INTERNAL_SERVER_ERROR, "invalid redirect url")
        })?,
    );
    Ok((StatusCode::FOUND, headers))
}

async fn revoke_account(
    State(state): State<AppState>,
    Path(connector_account_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let account_id = Uuid::parse_str(&connector_account_id).map_err(|_| {
        ConnectorRouteError::new(StatusCode::BAD_REQUEST, "invalid connector account id")
    })?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(
        service
            .revoke_account(account_id, auth_context.user_id)
            .await?,
    ))
}

async fn sync_account(
    State(state): State<AppState>,
    Path(connector_account_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let account_id = Uuid::parse_str(&connector_account_id).map_err(|_| {
        ConnectorRouteError::new(StatusCode::BAD_REQUEST, "invalid connector account id")
    })?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(
        service
            .sync_account(
                &state.config,
                &state.http_client,
                account_id,
                auth_context.user_id,
            )
            .await?,
    ))
}

async fn latest_task_snapshot(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(
        service.latest_task_snapshot(auth_context.user_id).await?,
    ))
}

async fn latest_briefing_snapshot(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(
        service
            .latest_briefing_snapshot(auth_context.user_id)
            .await?,
    ))
}

async fn list_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConnectorRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConnectorService::new(state.db.clone());
    Ok(Json(
        service.list_notifications(auth_context.user_id).await?,
    ))
}

async fn require_auth_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<althea_core::dto::AuthContextDto, ConnectorRouteError> {
    let token = extract_session_token(&state.config, headers).ok_or_else(|| {
        ConnectorRouteError::new(StatusCode::UNAUTHORIZED, "missing session token")
    })?;
    let service = IdentityService::new(state.db.clone());
    service
        .get_auth_context_from_token(&state.config, &token)
        .await?
        .ok_or_else(|| ConnectorRouteError::new(StatusCode::UNAUTHORIZED, "session is not valid"))
}

#[derive(Debug)]
struct ConnectorRouteError {
    status: StatusCode,
    message: String,
}

impl ConnectorRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for ConnectorRouteError {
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

impl IntoResponse for ConnectorRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
