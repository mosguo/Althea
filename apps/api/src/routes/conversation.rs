use althea_core::{
    dto::{AuthContextDto, CreateConversationInput, SendConversationMessageInput},
    error::AppError,
};
use althea_services::{conversation::ConversationService, identity::IdentityService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{routes::auth::extract_session_token, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/conversations",
            get(list_conversations).post(create_conversation),
        )
        .route("/conversations/{conversation_id}", get(get_conversation))
        .route(
            "/conversations/{conversation_id}/timeline",
            get(get_timeline),
        )
        .route(
            "/conversations/{conversation_id}/messages",
            post(send_message),
        )
        .route("/memories", get(list_memories))
}

async fn list_conversations(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConversationService::new(state.db.clone());
    Ok(Json(service.list_for_user(auth_context.user_id).await?))
}

#[derive(Debug, Deserialize)]
struct CreateConversationBody {
    title: String,
    assistant_instance_id: Option<String>,
}

async fn create_conversation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateConversationBody>,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(ConversationRouteError::new(
            StatusCode::BAD_REQUEST,
            "conversation title is required",
        ));
    }

    let assistant_instance_id = body
        .assistant_instance_id
        .as_deref()
        .map(|value| {
            Uuid::parse_str(value).map_err(|_| {
                ConversationRouteError::new(
                    StatusCode::BAD_REQUEST,
                    "invalid assistant instance id",
                )
            })
        })
        .transpose()?;

    let service = ConversationService::new(state.db.clone());
    let conversation = service
        .create(CreateConversationInput {
            user_id: auth_context.user_id,
            organization_id: auth_context.organization_id,
            assistant_instance_id,
            title: title.to_owned(),
        })
        .await?;

    Ok((StatusCode::CREATED, Json(conversation)))
}

async fn get_conversation(
    State(state): State<AppState>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let conversation_id = Uuid::parse_str(&conversation_id).map_err(|_| {
        ConversationRouteError::new(StatusCode::BAD_REQUEST, "invalid conversation id")
    })?;
    let service = ConversationService::new(state.db.clone());
    let Some(conversation) = service
        .get_detail(conversation_id, auth_context.user_id)
        .await?
    else {
        return Err(ConversationRouteError::new(
            StatusCode::NOT_FOUND,
            "conversation not found",
        ));
    };

    Ok(Json(conversation))
}

#[derive(Debug, Deserialize)]
struct SendMessageBody {
    content: String,
}

async fn send_message(
    State(state): State<AppState>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<SendMessageBody>,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let conversation_id = Uuid::parse_str(&conversation_id).map_err(|_| {
        ConversationRouteError::new(StatusCode::BAD_REQUEST, "invalid conversation id")
    })?;
    let service = ConversationService::new(state.db.clone());
    let conversation = service
        .send_message(SendConversationMessageInput {
            user_id: auth_context.user_id,
            conversation_id,
            content: body.content,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(conversation)))
}

async fn get_timeline(
    State(state): State<AppState>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let conversation_id = Uuid::parse_str(&conversation_id).map_err(|_| {
        ConversationRouteError::new(StatusCode::BAD_REQUEST, "invalid conversation id")
    })?;
    let service = ConversationService::new(state.db.clone());
    let Some(events) = service
        .timeline(conversation_id, auth_context.user_id)
        .await?
    else {
        return Err(ConversationRouteError::new(
            StatusCode::NOT_FOUND,
            "conversation not found",
        ));
    };

    Ok(Json(events))
}

async fn list_memories(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ConversationRouteError> {
    let auth_context = require_auth_context(&state, &headers).await?;
    let service = ConversationService::new(state.db.clone());
    Ok(Json(service.list_memories(auth_context.user_id).await?))
}

async fn require_auth_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthContextDto, ConversationRouteError> {
    let token = extract_session_token(&state.config, headers).ok_or_else(|| {
        ConversationRouteError::new(StatusCode::UNAUTHORIZED, "missing session token")
    })?;
    let service = IdentityService::new(state.db.clone());
    service
        .get_auth_context_from_token(&state.config, &token)
        .await?
        .ok_or_else(|| {
            ConversationRouteError::new(StatusCode::UNAUTHORIZED, "session is not valid")
        })
}

#[derive(Debug)]
struct ConversationRouteError {
    status: StatusCode,
    message: String,
}

impl ConversationRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for ConversationRouteError {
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

impl IntoResponse for ConversationRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
