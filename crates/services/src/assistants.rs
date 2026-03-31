use althea_core::{
    dto::CreateAssistantInstanceInput,
    error::{AppError, AppResult},
    model::{AssistantDefinition, AssistantInstance, AssistantVersion},
};
use althea_db::repositories::assistants::AssistantRepository;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AssistantService {
    repo: AssistantRepository,
}

impl AssistantService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: AssistantRepository::new(pool),
        }
    }

    pub async fn list_catalog(&self) -> AppResult<Vec<AssistantDefinition>> {
        self.repo.list_definitions().await
    }

    pub async fn get_definition(
        &self,
        definition_id: Uuid,
    ) -> AppResult<Option<(AssistantDefinition, Option<AssistantVersion>)>> {
        let Some(definition) = self.repo.find_definition_by_id(definition_id).await? else {
            return Ok(None);
        };
        let version = self
            .repo
            .find_default_version_for_definition(definition_id)
            .await?;
        Ok(Some((definition, version)))
    }

    pub async fn list_instances_for_user(
        &self,
        user_id: Uuid,
    ) -> AppResult<Vec<AssistantInstance>> {
        self.repo.list_instances_for_user(user_id).await
    }

    pub async fn create_instance(
        &self,
        input: CreateAssistantInstanceInput,
    ) -> AppResult<AssistantInstance> {
        self.repo.create_instance(input).await
    }

    pub async fn upgrade_instance(
        &self,
        instance_id: Uuid,
        user_id: Uuid,
        version_id: Uuid,
    ) -> AppResult<AssistantInstance> {
        let Some(instance) = self
            .repo
            .find_instance_for_user(instance_id, user_id)
            .await?
        else {
            return Err(AppError::NotFound("assistant instance"));
        };
        let Some(version) = self.repo.find_version_by_id(version_id).await? else {
            return Err(AppError::NotFound("assistant version"));
        };
        if version.assistant_definition_id != instance.assistant_definition_id {
            return Err(AppError::Validation(
                "assistant version does not match the instance definition",
            ));
        }
        self.repo.upgrade_instance(instance_id, version_id).await
    }

    pub async fn suspend_instance(
        &self,
        instance_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<AssistantInstance> {
        let Some(_instance) = self
            .repo
            .find_instance_for_user(instance_id, user_id)
            .await?
        else {
            return Err(AppError::NotFound("assistant instance"));
        };
        self.repo
            .set_instance_status(instance_id, "suspended")
            .await
    }
}
