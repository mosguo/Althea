use althea_core::{
    dto::{CreateApprovalInput, DecideApprovalInput},
    error::{AppError, AppResult},
    model::{ApprovalRecord, AuditLog},
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool, Row};
use uuid::Uuid;

use crate::queries::governance;

#[derive(Debug, Clone)]
pub struct GovernanceRepository {
    pool: PgPool,
}

impl GovernanceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_approvals(
        &self,
        organization_id: Uuid,
        status: Option<&str>,
        limit: i64,
    ) -> AppResult<Vec<ApprovalRecord>> {
        let records = sqlx::query_as::<_, ApprovalRecordRow>(governance::LIST_APPROVALS)
            .bind(organization_id)
            .bind(status)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_approval_by_id(
        &self,
        approval_id: Uuid,
    ) -> AppResult<Option<ApprovalRecord>> {
        let record = sqlx::query_as::<_, ApprovalRecordRow>(governance::FIND_APPROVAL_BY_ID)
            .bind(approval_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.map(Into::into))
    }

    pub async fn create_approval(
        &self,
        organization_id: Uuid,
        requested_by_user_id: Uuid,
        input: CreateApprovalInput,
    ) -> AppResult<ApprovalRecord> {
        let record = sqlx::query_as::<_, ApprovalRecordRow>(governance::INSERT_APPROVAL)
            .bind(organization_id)
            .bind(input.user_id)
            .bind(requested_by_user_id)
            .bind(input.subject_type)
            .bind(input.subject_id)
            .bind(input.reason)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn decide_approval(
        &self,
        approval_id: Uuid,
        input: DecideApprovalInput,
    ) -> AppResult<ApprovalRecord> {
        let record = sqlx::query_as::<_, ApprovalRecordRow>(governance::DECIDE_APPROVAL)
            .bind(approval_id)
            .bind(input.status)
            .bind(input.reason)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn insert_audit_log(
        &self,
        organization_id: Uuid,
        actor_user_id: Uuid,
        action: &str,
        subject_type: &str,
        subject_id: Option<Uuid>,
        metadata: Value,
    ) -> AppResult<AuditLog> {
        let record = sqlx::query_as::<_, AuditLogRow>(governance::INSERT_AUDIT_LOG)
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

    pub async fn list_audit_logs(
        &self,
        organization_id: Uuid,
        limit: i64,
    ) -> AppResult<Vec<AuditLog>> {
        let records = sqlx::query_as::<_, AuditLogRow>(governance::LIST_AUDIT_LOGS)
            .bind(organization_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn count_approvals_by_status(
        &self,
        organization_id: Uuid,
        status: &str,
    ) -> AppResult<i64> {
        let row = sqlx::query(governance::COUNT_APPROVALS_BY_STATUS)
            .bind(organization_id)
            .bind(status)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(row.get::<i64, _>("value"))
    }

    pub async fn count_unread_notifications(&self, organization_id: Uuid) -> AppResult<i64> {
        let row = sqlx::query(governance::COUNT_UNREAD_NOTIFICATIONS)
            .bind(organization_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(row.get::<i64, _>("value"))
    }

    pub async fn count_active_connectors(&self, organization_id: Uuid) -> AppResult<i64> {
        let row = sqlx::query(governance::COUNT_ACTIVE_CONNECTORS)
            .bind(organization_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(row.get::<i64, _>("value"))
    }
}

#[derive(Debug, FromRow)]
struct ApprovalRecordRow {
    id: Uuid,
    organization_id: Uuid,
    user_id: Option<Uuid>,
    requested_by_user_id: Option<Uuid>,
    subject_type: String,
    subject_id: Option<Uuid>,
    status: String,
    reason: Option<String>,
    decided_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ApprovalRecordRow> for ApprovalRecord {
    fn from(value: ApprovalRecordRow) -> Self {
        Self {
            id: value.id,
            organization_id: value.organization_id,
            user_id: value.user_id,
            requested_by_user_id: value.requested_by_user_id,
            subject_type: value.subject_type,
            subject_id: value.subject_id,
            status: value.status,
            reason: value.reason,
            decided_at: value.decided_at,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct AuditLogRow {
    id: Uuid,
    organization_id: Option<Uuid>,
    actor_user_id: Option<Uuid>,
    action: String,
    subject_type: String,
    subject_id: Option<Uuid>,
    metadata: Value,
    created_at: DateTime<Utc>,
}

impl From<AuditLogRow> for AuditLog {
    fn from(value: AuditLogRow) -> Self {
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
