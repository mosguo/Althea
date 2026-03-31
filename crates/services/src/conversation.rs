use althea_core::{
    dto::{CreateConversationInput, SendConversationMessageInput},
    error::{AppError, AppResult},
    model::{Conversation, ConversationEvent, ConversationSummary, Memory},
};
use althea_db::repositories::{
    assistants::AssistantRepository, conversations::ConversationRepository,
};
use serde::Serialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ConversationService {
    repo: ConversationRepository,
    assistant_repo: AssistantRepository,
}

impl ConversationService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: ConversationRepository::new(pool.clone()),
            assistant_repo: AssistantRepository::new(pool),
        }
    }

    pub async fn list_for_user(&self, user_id: uuid::Uuid) -> AppResult<Vec<Conversation>> {
        self.repo.list_for_user(user_id).await
    }

    pub async fn get_detail(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<ConversationDetail>> {
        let Some(conversation) = self.repo.find_for_user(conversation_id, user_id).await? else {
            return Ok(None);
        };
        let events = self.repo.list_events(conversation_id).await?;
        let summary = self.repo.find_summary(conversation_id).await?;
        Ok(Some(ConversationDetail {
            conversation,
            events,
            summary,
        }))
    }

    pub async fn create(&self, input: CreateConversationInput) -> AppResult<ConversationDetail> {
        if let Some(assistant_instance_id) = input.assistant_instance_id {
            let instance = self
                .assistant_repo
                .find_instance_for_user(assistant_instance_id, input.user_id)
                .await?;
            if instance.is_none() {
                return Err(AppError::NotFound("assistant instance"));
            }
        }

        let conversation = self.repo.create(input).await?;
        Ok(ConversationDetail {
            conversation,
            events: Vec::new(),
            summary: None,
        })
    }

    pub async fn send_message(
        &self,
        input: SendConversationMessageInput,
    ) -> AppResult<ConversationDetail> {
        let Some(conversation) = self
            .repo
            .find_for_user(input.conversation_id, input.user_id)
            .await?
        else {
            return Err(AppError::NotFound("conversation"));
        };

        if input.content.trim().is_empty() {
            return Err(AppError::Validation("message content is required"));
        }

        self.repo
            .append_event(
                conversation.id,
                "user",
                Some(input.user_id),
                "user_message",
                json!({
                    "text": input.content.trim(),
                    "format": "plain_text",
                }),
            )
            .await?;
        let assistant_reply = self.generate_assistant_reply(&conversation, input.content.trim());
        self.repo
            .append_event(
                conversation.id,
                "assistant",
                conversation.assistant_instance_id,
                "assistant_message",
                json!({
                    "text": assistant_reply,
                    "format": "plain_text",
                }),
            )
            .await?;
        let conversation = self.repo.touch(conversation.id).await?;
        let events = self.repo.list_events(conversation.id).await?;
        let summary_text = self.build_summary(&conversation, &events);
        let summary = self
            .repo
            .upsert_summary(conversation.id, &summary_text)
            .await?;
        self.apply_memory_hooks(
            input.user_id,
            conversation.organization_id,
            conversation.id,
            input.content.trim(),
            &summary_text,
        )
        .await?;

        Ok(ConversationDetail {
            conversation,
            events,
            summary: Some(summary),
        })
    }

    pub async fn timeline(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<Vec<ConversationEvent>>> {
        let Some(_conversation) = self.repo.find_for_user(conversation_id, user_id).await? else {
            return Ok(None);
        };
        Ok(Some(self.repo.list_events(conversation_id).await?))
    }

    pub async fn list_memories(&self, user_id: Uuid) -> AppResult<Vec<Memory>> {
        self.repo.list_memories_for_user(user_id).await
    }

    fn generate_assistant_reply(&self, conversation: &Conversation, user_message: &str) -> String {
        format!(
            "Althea 已記錄你的請求：「{}」。接下來我會以 {} 的脈絡整理下一步，並把重點收進這個對話摘要。",
            user_message, conversation.title
        )
    }

    fn build_summary(&self, conversation: &Conversation, events: &[ConversationEvent]) -> String {
        let latest_user_message = events.iter().rev().find_map(|event| {
            (event.event_type == "user_message")
                .then(|| event.content.get("text").and_then(|value| value.as_str()))
                .flatten()
        });
        let total_messages = events
            .iter()
            .filter(|event| {
                matches!(
                    event.event_type.as_str(),
                    "user_message" | "assistant_message"
                )
            })
            .count();

        match latest_user_message {
            Some(text) => format!(
                "Conversation '{}' currently has {} message events. Latest user intent: {}",
                conversation.title, total_messages, text
            ),
            None => format!(
                "Conversation '{}' currently has {} timeline events and is ready for the next turn.",
                conversation.title, total_messages
            ),
        }
    }

    async fn apply_memory_hooks(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        conversation_id: Uuid,
        user_message: &str,
        summary_text: &str,
    ) -> AppResult<()> {
        if let Some(memory_text) = extract_memory_text(user_message) {
            self.repo
                .upsert_memory(
                    user_id,
                    organization_id,
                    Some(conversation_id),
                    "user-explicit-memory",
                    &memory_text,
                    "conversation",
                    3,
                )
                .await?;
        } else {
            self.repo
                .upsert_memory(
                    user_id,
                    organization_id,
                    Some(conversation_id),
                    "conversation-latest-summary",
                    summary_text,
                    "conversation_summary",
                    1,
                )
                .await?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversationDetail {
    pub conversation: Conversation,
    pub events: Vec<ConversationEvent>,
    pub summary: Option<ConversationSummary>,
}

fn extract_memory_text(user_message: &str) -> Option<String> {
    let lower = user_message.to_lowercase();
    let prefix = "remember:";
    let index = lower.find(prefix)?;
    let memory = user_message[index + prefix.len()..].trim();
    (!memory.is_empty()).then(|| memory.to_owned())
}
