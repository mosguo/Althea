use althea_core::{
    dto::CreateAssistantInstanceInput,
    error::{AppError, AppResult},
    model::{AssistantDefinition, AssistantInstance, AssistantVersion},
};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::queries::assistants;

#[derive(Debug, Clone)]
pub struct AssistantRepository {
    pool: PgPool,
}

impl AssistantRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_definitions(&self) -> AppResult<Vec<AssistantDefinition>> {
        let records =
            sqlx::query_as::<_, AssistantDefinitionRecord>(assistants::LIST_ASSISTANT_DEFINITIONS)
                .fetch_all(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_definition_by_code(
        &self,
        code: &str,
    ) -> AppResult<Option<AssistantDefinition>> {
        let record = sqlx::query_as::<_, AssistantDefinitionRecord>(
            assistants::FIND_ASSISTANT_DEFINITION_BY_CODE,
        )
        .bind(code)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_definition_by_id(
        &self,
        definition_id: Uuid,
    ) -> AppResult<Option<AssistantDefinition>> {
        let record = sqlx::query_as::<_, AssistantDefinitionRecord>(
            assistants::FIND_ASSISTANT_DEFINITION_BY_ID,
        )
        .bind(definition_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_default_version_for_definition(
        &self,
        definition_id: Uuid,
    ) -> AppResult<Option<AssistantVersion>> {
        let record = sqlx::query_as::<_, AssistantVersionRecord>(
            assistants::FIND_DEFAULT_ASSISTANT_VERSION_BY_DEFINITION_ID,
        )
        .bind(definition_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_version_by_id(
        &self,
        version_id: Uuid,
    ) -> AppResult<Option<AssistantVersion>> {
        let record =
            sqlx::query_as::<_, AssistantVersionRecord>(assistants::FIND_ASSISTANT_VERSION_BY_ID)
                .bind(version_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn list_instances_for_user(
        &self,
        user_id: Uuid,
    ) -> AppResult<Vec<AssistantInstance>> {
        let records = sqlx::query_as::<_, AssistantInstanceRecord>(
            assistants::LIST_ASSISTANT_INSTANCES_FOR_USER,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn create_instance(
        &self,
        input: CreateAssistantInstanceInput,
    ) -> AppResult<AssistantInstance> {
        let record =
            sqlx::query_as::<_, AssistantInstanceRecord>(assistants::INSERT_ASSISTANT_INSTANCE)
                .bind(input.user_id)
                .bind(input.organization_id)
                .bind(input.assistant_definition_id)
                .bind(input.assistant_version_id)
                .bind(input.display_name)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn find_instance_for_user(
        &self,
        instance_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<AssistantInstance>> {
        let record = sqlx::query_as::<_, AssistantInstanceRecord>(
            assistants::FIND_ASSISTANT_INSTANCE_BY_ID_AND_USER,
        )
        .bind(instance_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn upgrade_instance(
        &self,
        instance_id: Uuid,
        version_id: Uuid,
    ) -> AppResult<AssistantInstance> {
        let record = sqlx::query_as::<_, AssistantInstanceRecord>(
            assistants::UPDATE_ASSISTANT_INSTANCE_VERSION,
        )
        .bind(instance_id)
        .bind(version_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn set_instance_status(
        &self,
        instance_id: Uuid,
        status: &str,
    ) -> AppResult<AssistantInstance> {
        let record = sqlx::query_as::<_, AssistantInstanceRecord>(
            assistants::UPDATE_ASSISTANT_INSTANCE_STATUS,
        )
        .bind(instance_id)
        .bind(status)
        .fetch_one(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }
}

#[derive(Debug, FromRow)]
struct AssistantDefinitionRecord {
    id: Uuid,
    code: String,
    name: String,
    summary: String,
    work_type: String,
    capability_level: String,
    is_active: bool,
}

impl From<AssistantDefinitionRecord> for AssistantDefinition {
    fn from(value: AssistantDefinitionRecord) -> Self {
        Self {
            id: value.id,
            code: value.code,
            name: value.name,
            summary: value.summary,
            work_type: value.work_type,
            capability_level: value.capability_level,
            is_active: value.is_active,
        }
    }
}

#[derive(Debug, FromRow)]
struct AssistantVersionRecord {
    id: Uuid,
    assistant_definition_id: Uuid,
    version_label: String,
    release_notes: String,
    is_default: bool,
}

impl From<AssistantVersionRecord> for AssistantVersion {
    fn from(value: AssistantVersionRecord) -> Self {
        Self {
            id: value.id,
            assistant_definition_id: value.assistant_definition_id,
            version_label: value.version_label,
            release_notes: value.release_notes,
            is_default: value.is_default,
        }
    }
}

#[derive(Debug, FromRow)]
struct AssistantInstanceRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    assistant_definition_id: Uuid,
    assistant_version_id: Uuid,
    display_name: String,
    status: String,
}

impl From<AssistantInstanceRecord> for AssistantInstance {
    fn from(value: AssistantInstanceRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            assistant_definition_id: value.assistant_definition_id,
            assistant_version_id: value.assistant_version_id,
            display_name: value.display_name,
            status: value.status,
        }
    }
}
