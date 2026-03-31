use althea_core::{
    dto::CreateConversationInput,
    error::{AppError, AppResult},
    model::{Conversation, ConversationEvent, ConversationSummary, Memory},
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::queries::conversations;

#[derive(Debug, Clone)]
pub struct ConversationRepository {
    pool: PgPool,
}

impl ConversationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_for_user(&self, user_id: Uuid) -> AppResult<Vec<Conversation>> {
        let records =
            sqlx::query_as::<_, ConversationRecord>(conversations::LIST_CONVERSATIONS_FOR_USER)
                .bind(user_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_for_user(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<Conversation>> {
        let record = sqlx::query_as::<_, ConversationRecord>(
            conversations::FIND_CONVERSATION_BY_ID_AND_USER,
        )
        .bind(conversation_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn create(&self, input: CreateConversationInput) -> AppResult<Conversation> {
        let record = sqlx::query_as::<_, ConversationRecord>(conversations::INSERT_CONVERSATION)
            .bind(input.user_id)
            .bind(input.organization_id)
            .bind(input.assistant_instance_id)
            .bind(input.title)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn list_events(&self, conversation_id: Uuid) -> AppResult<Vec<ConversationEvent>> {
        let records = sqlx::query_as::<_, ConversationEventRecord>(
            conversations::LIST_EVENTS_FOR_CONVERSATION,
        )
        .bind(conversation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_summary(
        &self,
        conversation_id: Uuid,
    ) -> AppResult<Option<ConversationSummary>> {
        let record = sqlx::query_as::<_, ConversationSummaryRecord>(
            conversations::FIND_SUMMARY_FOR_CONVERSATION,
        )
        .bind(conversation_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn append_event(
        &self,
        conversation_id: Uuid,
        actor_type: &str,
        actor_id: Option<Uuid>,
        event_type: &str,
        content: Value,
    ) -> AppResult<ConversationEvent> {
        let record = sqlx::query_as::<_, ConversationEventRecord>(conversations::INSERT_EVENT)
            .bind(conversation_id)
            .bind(actor_type)
            .bind(actor_id)
            .bind(event_type)
            .bind(content)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn touch(&self, conversation_id: Uuid) -> AppResult<Conversation> {
        let record = sqlx::query_as::<_, ConversationRecord>(conversations::TOUCH_CONVERSATION)
            .bind(conversation_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn upsert_summary(
        &self,
        conversation_id: Uuid,
        summary: &str,
    ) -> AppResult<ConversationSummary> {
        let record = sqlx::query_as::<_, ConversationSummaryRecord>(
            conversations::UPSERT_SUMMARY_FOR_CONVERSATION,
        )
        .bind(conversation_id)
        .bind(summary)
        .fetch_one(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn list_memories_for_user(&self, user_id: Uuid) -> AppResult<Vec<Memory>> {
        let records = sqlx::query_as::<_, MemoryRecord>(conversations::LIST_MEMORIES_FOR_USER)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn upsert_memory(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        conversation_id: Option<Uuid>,
        memory_key: &str,
        memory_text: &str,
        source: &str,
        importance: i16,
    ) -> AppResult<Memory> {
        let record = sqlx::query_as::<_, MemoryRecord>(conversations::UPSERT_MEMORY)
            .bind(user_id)
            .bind(organization_id)
            .bind(conversation_id)
            .bind(memory_key)
            .bind(memory_text)
            .bind(source)
            .bind(importance)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }
}

#[derive(Debug, FromRow)]
struct ConversationRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    assistant_instance_id: Option<Uuid>,
    title: String,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ConversationRecord> for Conversation {
    fn from(value: ConversationRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            assistant_instance_id: value.assistant_instance_id,
            title: value.title,
            status: value.status,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ConversationEventRecord {
    id: Uuid,
    conversation_id: Uuid,
    actor_type: String,
    actor_id: Option<Uuid>,
    event_type: String,
    sequence_no: i64,
    content: Value,
    created_at: DateTime<Utc>,
}

impl From<ConversationEventRecord> for ConversationEvent {
    fn from(value: ConversationEventRecord) -> Self {
        Self {
            id: value.id,
            conversation_id: value.conversation_id,
            actor_type: value.actor_type,
            actor_id: value.actor_id,
            event_type: value.event_type,
            sequence_no: value.sequence_no,
            content: value.content,
            created_at: value.created_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ConversationSummaryRecord {
    id: Uuid,
    conversation_id: Uuid,
    summary: String,
    summary_version: i32,
    generated_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ConversationSummaryRecord> for ConversationSummary {
    fn from(value: ConversationSummaryRecord) -> Self {
        Self {
            id: value.id,
            conversation_id: value.conversation_id,
            summary: value.summary,
            summary_version: value.summary_version,
            generated_at: value.generated_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct MemoryRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    conversation_id: Option<Uuid>,
    memory_key: String,
    memory_text: String,
    source: String,
    importance: i16,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<MemoryRecord> for Memory {
    fn from(value: MemoryRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            conversation_id: value.conversation_id,
            memory_key: value.memory_key,
            memory_text: value.memory_text,
            source: value.source,
            importance: value.importance,
            status: value.status,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}
