use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssistantInstanceInput {
    pub user_id: Uuid,
    pub organization_id: Option<Uuid>,
    pub assistant_definition_id: Uuid,
    pub assistant_version_id: Uuid,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthBeginInput {
    pub provider: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthContextDto {
    pub user_id: Uuid,
    pub organization_id: Option<Uuid>,
    pub display_name: String,
    pub email: String,
    pub locale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateConversationInput {
    pub user_id: Uuid,
    pub organization_id: Option<Uuid>,
    pub assistant_instance_id: Option<Uuid>,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendConversationMessageInput {
    pub user_id: Uuid,
    pub conversation_id: Uuid,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorAuthorizeInput {
    pub provider: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnqueueJobInput {
    pub organization_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub connector_account_id: Option<Uuid>,
    pub job_type: String,
    pub queue_name: String,
    pub payload: serde_json::Value,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateQueueSettingsInput {
    pub is_paused: bool,
    pub concurrency: i32,
    pub rate_limit_per_minute: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateScheduleInput {
    pub organization_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub job_type: String,
    pub name: String,
    pub schedule_kind: String,
    pub schedule_expr: String,
    pub payload: serde_json::Value,
    pub queue_name: String,
    pub next_run_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateApprovalInput {
    pub user_id: Option<Uuid>,
    pub subject_type: String,
    pub subject_id: Option<Uuid>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecideApprovalInput {
    pub status: String,
    pub reason: Option<String>,
}
