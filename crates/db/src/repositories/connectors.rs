use althea_core::{
    error::{AppError, AppResult},
    model::{
        AuditLog, BriefingSnapshot, ConnectorAccount, ConnectorSyncState, ConnectorTokenRef, Job,
        NotificationMessage, TaskSnapshot,
    },
};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::queries::connectors;

#[derive(Debug, Clone)]
pub struct ConnectorRepository {
    pool: PgPool,
}

impl ConnectorRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_accounts_for_user(
        &self,
        user_id: Uuid,
    ) -> AppResult<Vec<ConnectorAccountWithSyncState>> {
        let records = sqlx::query_as::<_, ConnectorAccountWithSyncStateRecord>(
            connectors::LIST_CONNECTOR_ACCOUNTS_FOR_USER,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_account_for_user(
        &self,
        account_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<ConnectorAccount>> {
        let record = sqlx::query_as::<_, ConnectorAccountRecord>(
            connectors::FIND_CONNECTOR_ACCOUNT_BY_ID_AND_USER,
        )
        .bind(account_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_account_by_provider_account(
        &self,
        user_id: Uuid,
        provider: &str,
        provider_account_id: &str,
    ) -> AppResult<Option<ConnectorAccount>> {
        let record = sqlx::query_as::<_, ConnectorAccountRecord>(
            connectors::FIND_CONNECTOR_ACCOUNT_BY_PROVIDER_ACCOUNT,
        )
        .bind(user_id)
        .bind(provider)
        .bind(provider_account_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn create_account(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        provider: &str,
        provider_account_id: &str,
        label: &str,
    ) -> AppResult<ConnectorAccount> {
        let record =
            sqlx::query_as::<_, ConnectorAccountRecord>(connectors::INSERT_CONNECTOR_ACCOUNT)
                .bind(user_id)
                .bind(organization_id)
                .bind(provider)
                .bind(provider_account_id)
                .bind(label)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn update_account_authorization(
        &self,
        account_id: Uuid,
        organization_id: Option<Uuid>,
        provider_account_id: &str,
        label: &str,
    ) -> AppResult<ConnectorAccount> {
        let record = sqlx::query_as::<_, ConnectorAccountRecord>(
            connectors::UPDATE_CONNECTOR_ACCOUNT_AUTHORIZATION,
        )
        .bind(account_id)
        .bind(organization_id)
        .bind(provider_account_id)
        .bind(label)
        .fetch_one(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn upsert_token_ref(
        &self,
        connector_account_id: Uuid,
        access_token_ref: Option<&str>,
        refresh_token_ref: Option<&str>,
        token_expires_at: Option<DateTime<Utc>>,
        scopes: &[String],
    ) -> AppResult<ConnectorTokenRef> {
        let record =
            sqlx::query_as::<_, ConnectorTokenRefRecord>(connectors::UPSERT_CONNECTOR_TOKEN_REF)
                .bind(connector_account_id)
                .bind(access_token_ref)
                .bind(refresh_token_ref)
                .bind(token_expires_at)
                .bind(scopes)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn find_token_ref(
        &self,
        connector_account_id: Uuid,
    ) -> AppResult<Option<ConnectorTokenRef>> {
        let record =
            sqlx::query_as::<_, ConnectorTokenRefRecord>(connectors::FIND_CONNECTOR_TOKEN_REF)
                .bind(connector_account_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn upsert_sync_state(
        &self,
        connector_account_id: Uuid,
        status: &str,
        last_error: Option<&str>,
    ) -> AppResult<ConnectorSyncState> {
        let record =
            sqlx::query_as::<_, ConnectorSyncStateRecord>(connectors::UPSERT_CONNECTOR_SYNC_STATE)
                .bind(connector_account_id)
                .bind(status)
                .bind(last_error)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn mark_sync_started(
        &self,
        connector_account_id: Uuid,
    ) -> AppResult<ConnectorSyncState> {
        let record =
            sqlx::query_as::<_, ConnectorSyncStateRecord>(connectors::MARK_CONNECTOR_SYNC_STARTED)
                .bind(connector_account_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn mark_sync_completed(
        &self,
        connector_account_id: Uuid,
        status: &str,
        last_cursor: Option<&str>,
        last_error: Option<&str>,
    ) -> AppResult<ConnectorSyncState> {
        let record = sqlx::query_as::<_, ConnectorSyncStateRecord>(
            connectors::MARK_CONNECTOR_SYNC_COMPLETED,
        )
        .bind(connector_account_id)
        .bind(status)
        .bind(last_cursor)
        .bind(last_error)
        .fetch_one(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn revoke_account(&self, account_id: Uuid) -> AppResult<ConnectorAccount> {
        let record =
            sqlx::query_as::<_, ConnectorAccountRecord>(connectors::REVOKE_CONNECTOR_ACCOUNT)
                .bind(account_id)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn clear_token_ref(&self, connector_account_id: Uuid) -> AppResult<()> {
        sqlx::query_as::<_, ConnectorTokenRefRecord>(connectors::CLEAR_CONNECTOR_TOKEN_REF)
            .bind(connector_account_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(())
    }

    pub async fn upsert_task_snapshot(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        connector_account_id: Uuid,
        snapshot_date: NaiveDate,
        payload: Value,
    ) -> AppResult<TaskSnapshot> {
        let record = sqlx::query_as::<_, TaskSnapshotRecord>(connectors::UPSERT_TASK_SNAPSHOT)
            .bind(user_id)
            .bind(organization_id)
            .bind(connector_account_id)
            .bind(snapshot_date)
            .bind(payload)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn upsert_briefing_snapshot(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        connector_account_id: Uuid,
        snapshot_date: NaiveDate,
        payload: Value,
    ) -> AppResult<BriefingSnapshot> {
        let record =
            sqlx::query_as::<_, BriefingSnapshotRecord>(connectors::UPSERT_BRIEFING_SNAPSHOT)
                .bind(user_id)
                .bind(organization_id)
                .bind(connector_account_id)
                .bind(snapshot_date)
                .bind(payload)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn find_latest_task_snapshot(
        &self,
        user_id: Uuid,
    ) -> AppResult<Option<TaskSnapshot>> {
        let record =
            sqlx::query_as::<_, TaskSnapshotRecord>(connectors::FIND_LATEST_TASK_SNAPSHOT_FOR_USER)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn find_latest_briefing_snapshot(
        &self,
        user_id: Uuid,
    ) -> AppResult<Option<BriefingSnapshot>> {
        let record = sqlx::query_as::<_, BriefingSnapshotRecord>(
            connectors::FIND_LATEST_BRIEFING_SNAPSHOT_FOR_USER,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.map(Into::into))
    }

    pub async fn create_notification(
        &self,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        connector_account_id: Uuid,
        task_snapshot_id: Uuid,
        briefing_snapshot_id: Uuid,
        title: &str,
        body: &str,
        category: &str,
    ) -> AppResult<NotificationMessage> {
        let record =
            sqlx::query_as::<_, NotificationMessageRecord>(connectors::INSERT_NOTIFICATION_MESSAGE)
                .bind(user_id)
                .bind(organization_id)
                .bind(connector_account_id)
                .bind(task_snapshot_id)
                .bind(briefing_snapshot_id)
                .bind(title)
                .bind(body)
                .bind(category)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn list_notifications_for_user(
        &self,
        user_id: Uuid,
    ) -> AppResult<Vec<NotificationMessage>> {
        let records =
            sqlx::query_as::<_, NotificationMessageRecord>(connectors::LIST_NOTIFICATIONS_FOR_USER)
                .bind(user_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn create_audit_log(
        &self,
        organization_id: Option<Uuid>,
        actor_user_id: Option<Uuid>,
        action: &str,
        subject_type: &str,
        subject_id: Option<Uuid>,
        metadata: Value,
    ) -> AppResult<AuditLog> {
        let record = sqlx::query_as::<_, AuditLogRecord>(connectors::INSERT_AUDIT_LOG)
            .bind(organization_id)
            .bind(actor_user_id)
            .bind(action)
            .bind(subject_type)
            .bind(subject_id)
            .bind(metadata)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn create_job(
        &self,
        organization_id: Option<Uuid>,
        user_id: Uuid,
        connector_account_id: Uuid,
        task_snapshot_id: Uuid,
        briefing_snapshot_id: Uuid,
        notification_message_id: Uuid,
        job_type: &str,
        status: &str,
        payload: Value,
    ) -> AppResult<Job> {
        let record = sqlx::query_as::<_, JobRecord>(connectors::INSERT_JOB)
            .bind(organization_id)
            .bind(user_id)
            .bind(connector_account_id)
            .bind(task_snapshot_id)
            .bind(briefing_snapshot_id)
            .bind(notification_message_id)
            .bind(job_type)
            .bind(status)
            .bind(payload)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }
}

#[derive(Debug, Clone)]
pub struct ConnectorAccountWithSyncState {
    pub account: ConnectorAccount,
    pub sync_state: Option<ConnectorSyncState>,
}

#[derive(Debug, FromRow)]
struct ConnectorAccountRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    provider: String,
    provider_account_id: Option<String>,
    label: String,
    status: String,
    last_authorized_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ConnectorAccountRecord> for ConnectorAccount {
    fn from(value: ConnectorAccountRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            provider: value.provider,
            provider_account_id: value.provider_account_id,
            label: value.label,
            status: value.status,
            last_authorized_at: value.last_authorized_at,
            revoked_at: value.revoked_at,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ConnectorTokenRefRecord {
    id: Uuid,
    connector_account_id: Uuid,
    access_token_ref: Option<String>,
    refresh_token_ref: Option<String>,
    token_expires_at: Option<DateTime<Utc>>,
    scopes: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ConnectorTokenRefRecord> for ConnectorTokenRef {
    fn from(value: ConnectorTokenRefRecord) -> Self {
        Self {
            id: value.id,
            connector_account_id: value.connector_account_id,
            access_token_ref: value.access_token_ref,
            refresh_token_ref: value.refresh_token_ref,
            token_expires_at: value.token_expires_at,
            scopes: value.scopes,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ConnectorSyncStateRecord {
    id: Uuid,
    connector_account_id: Uuid,
    last_sync_started_at: Option<DateTime<Utc>>,
    last_sync_finished_at: Option<DateTime<Utc>>,
    last_sync_status: String,
    last_cursor: Option<String>,
    last_error: Option<String>,
    updated_at: DateTime<Utc>,
}

impl From<ConnectorSyncStateRecord> for ConnectorSyncState {
    fn from(value: ConnectorSyncStateRecord) -> Self {
        Self {
            id: value.id,
            connector_account_id: value.connector_account_id,
            last_sync_started_at: value.last_sync_started_at,
            last_sync_finished_at: value.last_sync_finished_at,
            last_sync_status: value.last_sync_status,
            last_cursor: value.last_cursor,
            last_error: value.last_error,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct TaskSnapshotRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    connector_account_id: Option<Uuid>,
    snapshot_date: NaiveDate,
    payload: Value,
    generated_at: DateTime<Utc>,
}

impl From<TaskSnapshotRecord> for TaskSnapshot {
    fn from(value: TaskSnapshotRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            connector_account_id: value.connector_account_id,
            snapshot_date: value.snapshot_date,
            payload: value.payload,
            generated_at: value.generated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct BriefingSnapshotRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    connector_account_id: Option<Uuid>,
    snapshot_date: NaiveDate,
    payload: Value,
    generated_at: DateTime<Utc>,
}

impl From<BriefingSnapshotRecord> for BriefingSnapshot {
    fn from(value: BriefingSnapshotRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            connector_account_id: value.connector_account_id,
            snapshot_date: value.snapshot_date,
            payload: value.payload,
            generated_at: value.generated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct NotificationMessageRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    connector_account_id: Option<Uuid>,
    task_snapshot_id: Option<Uuid>,
    briefing_snapshot_id: Option<Uuid>,
    title: String,
    body: String,
    category: String,
    status: String,
    created_at: DateTime<Utc>,
    read_at: Option<DateTime<Utc>>,
}

impl From<NotificationMessageRecord> for NotificationMessage {
    fn from(value: NotificationMessageRecord) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            organization_id: value.organization_id,
            connector_account_id: value.connector_account_id,
            task_snapshot_id: value.task_snapshot_id,
            briefing_snapshot_id: value.briefing_snapshot_id,
            title: value.title,
            body: value.body,
            category: value.category,
            status: value.status,
            created_at: value.created_at,
            read_at: value.read_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct AuditLogRecord {
    id: Uuid,
    organization_id: Option<Uuid>,
    actor_user_id: Option<Uuid>,
    action: String,
    subject_type: String,
    subject_id: Option<Uuid>,
    metadata: Value,
    created_at: DateTime<Utc>,
}

impl From<AuditLogRecord> for AuditLog {
    fn from(value: AuditLogRecord) -> Self {
        Self {
            id: value.id,
            organization_id: value.organization_id,
            actor_user_id: value.actor_user_id,
            action: value.action,
            subject_type: value.subject_type,
            subject_id: value.subject_id,
            metadata: value.metadata,
            created_at: value.created_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct JobRecord {
    id: Uuid,
    organization_id: Option<Uuid>,
    user_id: Option<Uuid>,
    schedule_id: Option<Uuid>,
    connector_account_id: Option<Uuid>,
    task_snapshot_id: Option<Uuid>,
    briefing_snapshot_id: Option<Uuid>,
    notification_message_id: Option<Uuid>,
    job_type: String,
    queue_name: String,
    status: String,
    payload: Value,
    attempts: i32,
    max_attempts: i32,
    priority: i32,
    queued_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    failed_at: Option<DateTime<Utc>>,
    error_message: Option<String>,
}

impl From<JobRecord> for Job {
    fn from(value: JobRecord) -> Self {
        Self {
            id: value.id,
            organization_id: value.organization_id,
            user_id: value.user_id,
            schedule_id: value.schedule_id,
            connector_account_id: value.connector_account_id,
            task_snapshot_id: value.task_snapshot_id,
            briefing_snapshot_id: value.briefing_snapshot_id,
            notification_message_id: value.notification_message_id,
            job_type: value.job_type,
            queue_name: value.queue_name,
            status: value.status,
            payload: value.payload,
            attempts: value.attempts,
            max_attempts: value.max_attempts,
            priority: value.priority,
            queued_at: value.queued_at,
            started_at: value.started_at,
            finished_at: value.finished_at,
            failed_at: value.failed_at,
            error_message: value.error_message,
        }
    }
}

#[derive(Debug, FromRow)]
struct ConnectorAccountWithSyncStateRecord {
    id: Uuid,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    provider: String,
    provider_account_id: Option<String>,
    label: String,
    status: String,
    last_authorized_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    sync_state_id: Option<Uuid>,
    sync_connector_account_id: Option<Uuid>,
    last_sync_started_at: Option<DateTime<Utc>>,
    last_sync_finished_at: Option<DateTime<Utc>>,
    last_sync_status: Option<String>,
    last_cursor: Option<String>,
    last_error: Option<String>,
    sync_updated_at: Option<DateTime<Utc>>,
}

impl From<ConnectorAccountWithSyncStateRecord> for ConnectorAccountWithSyncState {
    fn from(value: ConnectorAccountWithSyncStateRecord) -> Self {
        Self {
            account: ConnectorAccount {
                id: value.id,
                user_id: value.user_id,
                organization_id: value.organization_id,
                provider: value.provider,
                provider_account_id: value.provider_account_id,
                label: value.label,
                status: value.status,
                last_authorized_at: value.last_authorized_at,
                revoked_at: value.revoked_at,
                created_at: value.created_at,
                updated_at: value.updated_at,
            },
            sync_state: value.sync_state_id.map(|sync_state_id| ConnectorSyncState {
                id: sync_state_id,
                connector_account_id: value.sync_connector_account_id.unwrap_or(value.id),
                last_sync_started_at: value.last_sync_started_at,
                last_sync_finished_at: value.last_sync_finished_at,
                last_sync_status: value.last_sync_status.unwrap_or_else(|| "idle".to_owned()),
                last_cursor: value.last_cursor,
                last_error: value.last_error,
                updated_at: value.sync_updated_at.unwrap_or(value.updated_at),
            }),
        }
    }
}
