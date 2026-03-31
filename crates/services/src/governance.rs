use althea_core::{
    config::RuntimeConfig,
    dto::{CreateApprovalInput, DecideApprovalInput},
    error::{AppError, AppResult},
    model::{ApprovalRecord, AuditLog},
};
use althea_db::{
    repositories::governance::GovernanceRepository, repositories::jobs::JobRepository,
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct GovernanceService {
    repo: GovernanceRepository,
    jobs: JobRepository,
}

impl GovernanceService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: GovernanceRepository::new(pool.clone()),
            jobs: JobRepository::new(pool),
        }
    }

    pub async fn list_approvals(
        &self,
        organization_id: Uuid,
        status: Option<&str>,
        limit: i64,
    ) -> AppResult<Vec<ApprovalRecord>> {
        self.repo
            .list_approvals(organization_id, status, limit)
            .await
    }

    pub async fn list_audit_logs(
        &self,
        organization_id: Uuid,
        limit: i64,
    ) -> AppResult<Vec<AuditLog>> {
        self.repo.list_audit_logs(organization_id, limit).await
    }

    pub async fn create_approval(
        &self,
        organization_id: Uuid,
        requested_by_user_id: Uuid,
        input: CreateApprovalInput,
    ) -> AppResult<ApprovalRecord> {
        if input.subject_type.trim().is_empty() {
            return Err(AppError::Validation("subject_type is required"));
        }

        let approval = self
            .repo
            .create_approval(organization_id, requested_by_user_id, input)
            .await?;

        self.repo
            .insert_audit_log(
                organization_id,
                requested_by_user_id,
                "approval_requested",
                "approval_record",
                Some(approval.id),
                json!({
                    "status": approval.status,
                    "subject_type": approval.subject_type,
                    "subject_id": approval.subject_id,
                }),
            )
            .await?;

        Ok(approval)
    }

    pub async fn decide_approval(
        &self,
        organization_id: Uuid,
        actor_user_id: Uuid,
        approval_id: Uuid,
        input: DecideApprovalInput,
    ) -> AppResult<ApprovalRecord> {
        if !matches!(input.status.as_str(), "approved" | "rejected") {
            return Err(AppError::Validation(
                "approval status must be approved or rejected",
            ));
        }

        let Some(existing) = self.repo.find_approval_by_id(approval_id).await? else {
            return Err(AppError::NotFound("approval"));
        };
        if existing.organization_id != organization_id {
            return Err(AppError::Validation(
                "approval does not belong to the active organization",
            ));
        }

        let approval = self.repo.decide_approval(approval_id, input).await?;
        self.repo
            .insert_audit_log(
                organization_id,
                actor_user_id,
                "approval_decided",
                "approval_record",
                Some(approval.id),
                json!({
                    "status": approval.status,
                    "subject_type": approval.subject_type,
                    "subject_id": approval.subject_id,
                }),
            )
            .await?;

        Ok(approval)
    }

    pub async fn scheduler_status(
        &self,
        queue_name: &str,
        config: &RuntimeConfig,
    ) -> AppResult<SchedulerStatusDto> {
        let settings = self
            .jobs
            .get_queue_settings(queue_name)
            .await?
            .unwrap_or_else(|| althea_core::model::QueueSetting {
                queue_name: queue_name.to_owned(),
                is_paused: false,
                concurrency: config.worker_concurrency,
                rate_limit_per_minute: config.queue_rate_limit_per_minute,
                updated_at: Utc::now(),
            });
        let schedules = self.jobs.list_schedules(100).await?;
        let due_schedule_count = schedules
            .iter()
            .filter(|schedule| {
                !schedule.is_paused
                    && schedule
                        .next_run_at
                        .is_some_and(|next_run| next_run <= Utc::now())
            })
            .count() as i32;
        let next_schedule_at = schedules
            .iter()
            .filter(|schedule| !schedule.is_paused)
            .filter_map(|schedule| schedule.next_run_at)
            .min();
        let queue_depth = self.jobs.count_by_status(queue_name, "queued").await? as i32;
        let running_jobs = self.jobs.count_by_status(queue_name, "running").await? as i32;
        let failed_jobs = self.jobs.count_by_status(queue_name, "failed").await? as i32;

        Ok(SchedulerStatusDto {
            queue_name: settings.queue_name,
            worker_poll_interval_ms: config.queue_poll_interval_ms,
            default_worker_concurrency: config.worker_concurrency,
            configured_concurrency: settings.concurrency,
            configured_rate_limit_per_minute: settings.rate_limit_per_minute,
            is_paused: settings.is_paused,
            due_schedule_count,
            next_schedule_at,
            queue_depth,
            running_jobs,
            failed_jobs,
            demo_mode: config.demo_mode,
            checked_at: Utc::now(),
        })
    }

    pub async fn admin_summary(
        &self,
        organization_id: Uuid,
        queue_name: &str,
        config: &RuntimeConfig,
    ) -> AppResult<AdminSummaryDto> {
        let scheduler = self.scheduler_status(queue_name, config).await?;
        let queue_depth = self.jobs.count_by_status(queue_name, "queued").await? as i32;
        let running_jobs = self.jobs.count_by_status(queue_name, "running").await? as i32;
        let failed_jobs = self.jobs.count_by_status(queue_name, "failed").await? as i32;
        let processed_per_minute = self.jobs.count_recent_completed(queue_name).await? as i32;
        let recent_jobs = self.jobs.list_recent(queue_name, 10).await?;
        let queue_metrics = self.jobs.list_metrics(queue_name, 24).await?;
        let recent_audit_logs = self.repo.list_audit_logs(organization_id, 8).await?;

        Ok(AdminSummaryDto {
            cards: AdminSummaryCards {
                pending_approvals: self
                    .repo
                    .count_approvals_by_status(organization_id, "pending")
                    .await? as i32,
                approved_approvals: self
                    .repo
                    .count_approvals_by_status(organization_id, "approved")
                    .await? as i32,
                unread_notifications: self
                    .repo
                    .count_unread_notifications(organization_id)
                    .await? as i32,
                active_connectors: self.repo.count_active_connectors(organization_id).await? as i32,
                queue_depth,
                failed_jobs,
            },
            scheduler,
            queue_cards: crate::jobs::QueueMetricCards {
                queue_depth,
                running_jobs,
                failed_jobs,
                processed_per_minute,
            },
            queue_metrics: queue_metrics.into_iter().map(Into::into).collect(),
            recent_jobs: recent_jobs.into_iter().map(Into::into).collect(),
            recent_audit_logs: recent_audit_logs.into_iter().map(Into::into).collect(),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SchedulerStatusDto {
    pub queue_name: String,
    pub worker_poll_interval_ms: u64,
    pub default_worker_concurrency: i32,
    pub configured_concurrency: i32,
    pub configured_rate_limit_per_minute: i32,
    pub is_paused: bool,
    pub due_schedule_count: i32,
    pub next_schedule_at: Option<DateTime<Utc>>,
    pub queue_depth: i32,
    pub running_jobs: i32,
    pub failed_jobs: i32,
    pub demo_mode: bool,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditLogDto {
    pub id: Uuid,
    pub action: String,
    pub subject_type: String,
    pub subject_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

impl From<AuditLog> for AuditLogDto {
    fn from(value: AuditLog) -> Self {
        Self {
            id: value.id,
            action: value.action,
            subject_type: value.subject_type,
            subject_id: value.subject_id,
            created_at: value.created_at,
            metadata: value.metadata,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminSummaryCards {
    pub pending_approvals: i32,
    pub approved_approvals: i32,
    pub unread_notifications: i32,
    pub active_connectors: i32,
    pub queue_depth: i32,
    pub failed_jobs: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminSummaryDto {
    pub cards: AdminSummaryCards,
    pub scheduler: SchedulerStatusDto,
    pub queue_cards: crate::jobs::QueueMetricCards,
    pub queue_metrics: Vec<crate::jobs::QueueMetricDto>,
    pub recent_jobs: Vec<crate::jobs::JobDto>,
    pub recent_audit_logs: Vec<AuditLogDto>,
}
