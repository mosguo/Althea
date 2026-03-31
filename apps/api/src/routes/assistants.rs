use althea_core::{dto::CreateAssistantInstanceInput, error::AppError};
use althea_services::{assistants::AssistantService, identity::IdentityService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{routes::auth::extract_session_token, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/assistants/catalog", get(list_catalog))
        .route(
            "/assistants/catalog/{assistant_definition_id}",
            get(get_definition),
        )
        .route(
            "/assistant-instances",
            get(list_instances).post(create_instance),
        )
        .route(
            "/assistant-instances/{assistant_instance_id}/upgrade",
            patch(upgrade_instance),
        )
        .route(
            "/assistant-instances/{assistant_instance_id}/suspend",
            patch(suspend_instance),
        )
}

async fn list_catalog(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let service = AssistantService::new(state.db.clone());
    Ok(Json(service.list_catalog().await?))
}

#[derive(Debug, Serialize)]
struct AssistantDefinitionDetailResponse {
    definition: althea_core::model::AssistantDefinition,
    default_version: Option<althea_core::model::AssistantVersion>,
}

async fn get_definition(
    State(state): State<AppState>,
    Path(assistant_definition_id): Path<String>,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let definition_id = Uuid::parse_str(&assistant_definition_id).map_err(|_| {
        AssistantRouteError::new(StatusCode::BAD_REQUEST, "invalid assistant definition id")
    })?;
    let service = AssistantService::new(state.db.clone());
    let Some((definition, default_version)) = service.get_definition(definition_id).await? else {
        return Err(AssistantRouteError::new(
            StatusCode::NOT_FOUND,
            "assistant definition not found",
        ));
    };

    Ok(Json(AssistantDefinitionDetailResponse {
        definition,
        default_version,
    }))
}

async fn list_instances(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = AssistantService::new(state.db.clone());
    Ok(Json(
        service
            .list_instances_for_user(auth_context.user_id)
            .await?,
    ))
}

#[derive(Debug, Deserialize)]
struct CreateAssistantInstanceBody {
    assistant_definition_id: String,
    assistant_version_id: String,
    display_name: String,
}

async fn create_instance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateAssistantInstanceBody>,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = AssistantService::new(state.db.clone());
    let instance = service
        .create_instance(CreateAssistantInstanceInput {
            user_id: auth_context.user_id,
            organization_id: auth_context.organization_id,
            assistant_definition_id: Uuid::parse_str(&body.assistant_definition_id).map_err(
                |_| {
                    AssistantRouteError::new(
                        StatusCode::BAD_REQUEST,
                        "invalid assistant definition id",
                    )
                },
            )?,
            assistant_version_id: Uuid::parse_str(&body.assistant_version_id).map_err(|_| {
                AssistantRouteError::new(StatusCode::BAD_REQUEST, "invalid assistant version id")
            })?,
            display_name: body.display_name,
        })
        .await?;
    Ok((StatusCode::CREATED, Json(instance)))
}

#[derive(Debug, Deserialize)]
struct UpgradeAssistantInstanceBody {
    assistant_version_id: String,
}

async fn upgrade_instance(
    State(state): State<AppState>,
    Path(assistant_instance_id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<UpgradeAssistantInstanceBody>,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = AssistantService::new(state.db.clone());
    let instance = service
        .upgrade_instance(
            Uuid::parse_str(&assistant_instance_id).map_err(|_| {
                AssistantRouteError::new(StatusCode::BAD_REQUEST, "invalid assistant instance id")
            })?,
            auth_context.user_id,
            Uuid::parse_str(&body.assistant_version_id).map_err(|_| {
                AssistantRouteError::new(StatusCode::BAD_REQUEST, "invalid assistant version id")
            })?,
        )
        .await?;
    Ok(Json(instance))
}

async fn suspend_instance(
    State(state): State<AppState>,
    Path(assistant_instance_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AssistantRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = AssistantService::new(state.db.clone());
    let instance = service
        .suspend_instance(
            Uuid::parse_str(&assistant_instance_id).map_err(|_| {
                AssistantRouteError::new(StatusCode::BAD_REQUEST, "invalid assistant instance id")
            })?,
            auth_context.user_id,
        )
        .await?;
    Ok(Json(instance))
}

async fn require_auth_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<althea_core::dto::AuthContextDto, AssistantRouteError> {
    let token = extract_session_token(&state.config, headers).ok_or_else(|| {
        AssistantRouteError::new(StatusCode::UNAUTHORIZED, "missing session token")
    })?;
    let service = IdentityService::new(state.db.clone());
    service
        .get_auth_context_from_token(&state.config, &token)
        .await?
        .ok_or_else(|| AssistantRouteError::new(StatusCode::UNAUTHORIZED, "session is not valid"))
}

#[derive(Debug)]
struct AssistantRouteError {
    status: StatusCode,
    message: String,
}

impl AssistantRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for AssistantRouteError {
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

impl IntoResponse for AssistantRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
