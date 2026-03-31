use althea_core::{
    dto::AuthContextDto,
    error::{AppError, AppResult},
    model::{Membership, OAuthIdentity, Organization, User, UserSession},
};
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::queries::identity;

#[derive(Debug, Clone)]
pub struct IdentityRepository {
    pool: PgPool,
}

impl IdentityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_user_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let record = sqlx::query_as::<_, UserRecord>(identity::FIND_USER_BY_EMAIL)
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_user_by_id(&self, user_id: Uuid) -> AppResult<Option<User>> {
        let record = sqlx::query_as::<_, UserRecord>(identity::FIND_USER_BY_ID)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_default_membership(&self, user_id: Uuid) -> AppResult<Option<Membership>> {
        let record =
            sqlx::query_as::<_, MembershipRecord>(identity::FIND_DEFAULT_MEMBERSHIP_BY_USER_ID)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn list_user_organizations(&self, user_id: Uuid) -> AppResult<Vec<Organization>> {
        let records =
            sqlx::query_as::<_, OrganizationRecord>(identity::LIST_ORGANIZATIONS_FOR_USER)
                .bind(user_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn build_auth_context(&self, email: &str) -> AppResult<Option<AuthContextDto>> {
        let Some(user) = self.find_user_by_email(email).await? else {
            return Ok(None);
        };

        let membership = self.find_default_membership(user.id).await?;

        Ok(Some(AuthContextDto {
            user_id: user.id,
            organization_id: membership.as_ref().map(|m| m.organization_id),
            display_name: user.display_name,
            email: user.email,
            locale: user.preferred_locale,
        }))
    }

    pub async fn upsert_user_by_email(
        &self,
        email: &str,
        display_name: &str,
        avatar_url: Option<&str>,
        preferred_locale: &str,
    ) -> AppResult<User> {
        let record = sqlx::query_as::<_, UserRecord>(identity::UPSERT_USER_BY_EMAIL)
            .bind(email)
            .bind(display_name)
            .bind(avatar_url)
            .bind(preferred_locale)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn create_organization(
        &self,
        slug: &str,
        name: &str,
        locale: &str,
    ) -> AppResult<Organization> {
        let record = sqlx::query_as::<_, OrganizationRecord>(identity::INSERT_ORGANIZATION)
            .bind(slug)
            .bind(name)
            .bind(locale)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn create_membership(
        &self,
        organization_id: Uuid,
        user_id: Uuid,
        role: &str,
        is_default: bool,
    ) -> AppResult<Membership> {
        let record = sqlx::query_as::<_, MembershipRecord>(identity::INSERT_MEMBERSHIP)
            .bind(organization_id)
            .bind(user_id)
            .bind(role)
            .bind(is_default)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn upsert_oauth_identity(
        &self,
        user_id: Uuid,
        provider: &str,
        provider_user_id: &str,
        email: Option<&str>,
    ) -> AppResult<OAuthIdentity> {
        let record = sqlx::query_as::<_, OAuthIdentityRecord>(identity::UPSERT_OAUTH_IDENTITY)
            .bind(user_id)
            .bind(provider)
            .bind(provider_user_id)
            .bind(email)
            .bind(Option::<&str>::None)
            .bind(Option::<&str>::None)
            .bind(Option::<DateTime<Utc>>::None)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn create_session(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        session_token_hash: &str,
        cookie_session_id: &str,
        user_agent: Option<&str>,
        expires_at: DateTime<Utc>,
    ) -> AppResult<UserSession> {
        let record = sqlx::query_as::<_, UserSessionRecord>(identity::INSERT_USER_SESSION)
            .bind(user_id)
            .bind(organization_id)
            .bind(session_token_hash)
            .bind(cookie_session_id)
            .bind(user_agent)
            .bind(expires_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn find_session_by_hash(
        &self,
        session_token_hash: &str,
    ) -> AppResult<Option<UserSession>> {
        let record = sqlx::query_as::<_, UserSessionRecord>(identity::FIND_SESSION_BY_HASH)
            .bind(session_token_hash)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_membership_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<Option<Membership>> {
        let record = sqlx::query_as::<_, MembershipRecord>(
            identity::FIND_MEMBERSHIP_BY_USER_AND_ORGANIZATION,
        )
        .bind(user_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn update_session_organization(
        &self,
        session_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<UserSession> {
        let record = sqlx::query_as::<_, UserSessionRecord>(identity::UPDATE_SESSION_ORGANIZATION)
            .bind(session_id)
            .bind(organization_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn revoke_session_by_hash(&self, session_token_hash: &str) -> AppResult<()> {
        sqlx::query(identity::REVOKE_SESSION_BY_HASH)
            .bind(session_token_hash)
            .execute(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(())
    }
}

#[derive(Debug, FromRow)]
struct UserRecord {
    id: Uuid,
    email: String,
    display_name: String,
    preferred_locale: String,
    is_active: bool,
}

impl From<UserRecord> for User {
    fn from(value: UserRecord) -> Self {
        Self {
            id: value.id,
            email: value.email,
            display_name: value.display_name,
            preferred_locale: value.preferred_locale,
            is_active: value.is_active,
        }
    }
}

#[derive(Debug, FromRow)]
struct MembershipRecord {
    id: Uuid,
    organization_id: Uuid,
    user_id: Uuid,
    role: String,
    is_default: bool,
}

impl From<MembershipRecord> for Membership {
    fn from(value: MembershipRecord) -> Self {
        Self {
            id: value.id,
            organization_id: value.organization_id,
            user_id: value.user_id,
            role: value.role,
            is_default: value.is_default,
        }
    }
}

#[derive(Debug, FromRow)]
struct OrganizationRecord {
    id: Uuid,
    slug: String,
    name: String,
    locale: String,
}

impl From<OrganizationRecord> for Organization {
    fn from(value: OrganizationRecord) -> Self {
        Self {
            id: value.id,
            slug: value.slug,
            name: value.name,
            locale: value.locale,
        }
    }
}

#[derive(Debug, FromRow)]
struct OAuthIdentityRecord {
    id: Uuid,
    user_id: Uuid,
    provider: String,
    provider_user_id: String,
    email: Option<String>,
}

impl From<OAuthIdentityRecord> for OAuthIdentity {
    fn from(value: OAuthIdentityRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            provider: value.provider,
            provider_user_id: value.provider_user_id,
            email: value.email,
        }
    }
}

#[derive(Debug, FromRow)]
struct UserSessionRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    session_token_hash: String,
}

impl From<UserSessionRecord> for UserSession {
    fn from(value: UserSessionRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            session_token_hash: value.session_token_hash,
        }
    }
}
