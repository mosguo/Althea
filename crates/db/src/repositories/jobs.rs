use althea_core::{
    dto::{CreateScheduleInput, EnqueueJobInput},
    error::{AppError, AppResult},
    model::{DeadLetterJob, Job, QueueMetric, QueueSetting, Schedule},
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool, Row};
use uuid::Uuid;

use crate::queries::jobs;

#[derive(Debug, Clone)]
pub struct JobRepository {
    pool: PgPool,
}

impl JobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn enqueue(&self, input: EnqueueJobInput) -> AppResult<Job> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::INSERT_JOB)
            .bind(input.organization_id)
            .bind(input.user_id)
            .bind(input.connector_account_id)
            .bind(input.job_type)
            .bind(input.queue_name)
            .bind(input.payload)
            .bind(input.priority)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(record.into())
    }

    pub async fn list_recent(&self, queue_name: &str, limit: i64) -> AppResult<Vec<Job>> {
        let records = sqlx::query_as::<_, JobRecord>(jobs::LIST_RECENT_JOBS)
            .bind(queue_name)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn find_by_id(&self, job_id: Uuid) -> AppResult<Option<Job>> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::FIND_JOB_BY_ID)
            .bind(job_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.map(Into::into))
    }

    pub async fn claim_next(&self, queue_name: &str) -> AppResult<Option<Job>> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::CLAIM_NEXT_JOB)
            .bind(queue_name)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.map(Into::into))
    }

    pub async fn complete(&self, job_id: Uuid) -> AppResult<Job> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::COMPLETE_JOB)
            .bind(job_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn fail(&self, job_id: Uuid, error_message: &str) -> AppResult<Job> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::FAIL_JOB)
            .bind(job_id)
            .bind(error_message)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn requeue(&self, job_id: Uuid) -> AppResult<Job> {
        let record = sqlx::query_as::<_, JobRecord>(jobs::REQUEUE_JOB)
            .bind(job_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn requeue_failed(&self, queue_name: &str) -> AppResult<Vec<Job>> {
        let records = sqlx::query_as::<_, JobRecord>(jobs::REQUEUE_FAILED_JOBS)
            .bind(queue_name)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn get_queue_settings(&self, queue_name: &str) -> AppResult<Option<QueueSetting>> {
        let record = sqlx::query_as::<_, QueueSettingRecord>(jobs::GET_QUEUE_SETTINGS)
            .bind(queue_name)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.map(Into::into))
    }

    pub async fn upsert_queue_settings(
        &self,
        queue_name: &str,
        is_paused: bool,
        concurrency: i32,
        rate_limit_per_minute: i32,
    ) -> AppResult<QueueSetting> {
        let record = sqlx::query_as::<_, QueueSettingRecord>(jobs::UPSERT_QUEUE_SETTINGS)
            .bind(queue_name)
            .bind(is_paused)
            .bind(concurrency)
            .bind(rate_limit_per_minute)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn count_recent_completed(&self, queue_name: &str) -> AppResult<i64> {
        let row = sqlx::query(jobs::COUNT_RECENT_COMPLETED_JOBS)
            .bind(queue_name)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(row.get::<i64, _>("value"))
    }

    pub async fn count_by_status(&self, queue_name: &str, status: &str) -> AppResult<i64> {
        let row = sqlx::query(jobs::COUNT_JOBS_BY_STATUS)
            .bind(queue_name)
            .bind(status)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(row.get::<i64, _>("value"))
    }

    pub async fn insert_dead_letter(
        &self,
        job_id: Option<Uuid>,
        queue_name: &str,
        job_type: &str,
        payload: Value,
        failure_reason: Option<&str>,
    ) -> AppResult<DeadLetterJob> {
        let record = sqlx::query_as::<_, DeadLetterJobRecord>(jobs::INSERT_DEAD_LETTER_JOB)
            .bind(job_id)
            .bind(queue_name)
            .bind(job_type)
            .bind(payload)
            .bind(failure_reason)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn list_dead_letter(
        &self,
        queue_name: &str,
        limit: i64,
    ) -> AppResult<Vec<DeadLetterJob>> {
        let records = sqlx::query_as::<_, DeadLetterJobRecord>(jobs::LIST_DEAD_LETTER_JOBS)
            .bind(queue_name)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn mark_dead_letter_retried(&self, dead_letter_id: Uuid) -> AppResult<DeadLetterJob> {
        let record = sqlx::query_as::<_, DeadLetterJobRecord>(jobs::MARK_DEAD_LETTER_RETRIED)
            .bind(dead_letter_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn create_schedule(&self, input: CreateScheduleInput) -> AppResult<Schedule> {
        let record = sqlx::query_as::<_, ScheduleRecord>(jobs::INSERT_SCHEDULE)
            .bind(input.organization_id)
            .bind(input.user_id)
            .bind(input.job_type)
            .bind(input.name)
            .bind(input.schedule_kind)
            .bind(input.schedule_expr)
            .bind(input.payload)
            .bind(input.next_run_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn list_schedules(&self, limit: i64) -> AppResult<Vec<Schedule>> {
        let records = sqlx::query_as::<_, ScheduleRecord>(jobs::LIST_SCHEDULES)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn list_due_schedules(&self, limit: i64) -> AppResult<Vec<Schedule>> {
        let records = sqlx::query_as::<_, ScheduleRecord>(jobs::LIST_DUE_SCHEDULES)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn touch_schedule_after_run(
        &self,
        schedule_id: Uuid,
        next_run_at: Option<DateTime<Utc>>,
    ) -> AppResult<Schedule> {
        let record = sqlx::query_as::<_, ScheduleRecord>(jobs::TOUCH_SCHEDULE_AFTER_RUN)
            .bind(schedule_id)
            .bind(next_run_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn list_metrics(&self, queue_name: &str, limit: i64) -> AppResult<Vec<QueueMetric>> {
        let records = sqlx::query_as::<_, QueueMetricRecord>(jobs::LIST_QUEUE_METRICS)
            .bind(queue_name)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(records.into_iter().map(Into::into).collect())
    }

    pub async fn insert_metric(
        &self,
        queue_name: &str,
        metric_name: &str,
        metric_value: f64,
    ) -> AppResult<QueueMetric> {
        let record = sqlx::query_as::<_, QueueMetricRecord>(jobs::INSERT_QUEUE_METRIC)
            .bind(queue_name)
            .bind(metric_name)
            .bind(metric_value)
            .fetch_one(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.into())
    }

    pub async fn find_job_relations(&self, job_id: Uuid) -> AppResult<Option<JobRelations>> {
        let record = sqlx::query_as::<_, JobRelationsRecord>(jobs::FIND_JOB_RELATIONS)
            .bind(job_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        Ok(record.map(Into::into))
    }
}

#[derive(Debug, Clone)]
pub struct JobRelations {
    pub job_id: Uuid,
    pub job_type: String,
    pub status: String,
    pub queue_name: String,
    pub connector_account_id: Option<Uuid>,
    pub connector_label: Option<String>,
    pub task_snapshot_id: Option<Uuid>,
    pub task_snapshot_date: Option<chrono::NaiveDate>,
    pub briefing_snapshot_id: Option<Uuid>,
    pub briefing_snapshot_date: Option<chrono::NaiveDate>,
    pub notification_message_id: Option<Uuid>,
    pub notification_title: Option<String>,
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
struct QueueSettingRecord {
    queue_name: String,
    is_paused: bool,
    concurrency: i32,
    rate_limit_per_minute: i32,
    updated_at: DateTime<Utc>,
}

impl From<QueueSettingRecord> for QueueSetting {
    fn from(value: QueueSettingRecord) -> Self {
        Self {
            queue_name: value.queue_name,
            is_paused: value.is_paused,
            concurrency: value.concurrency,
            rate_limit_per_minute: value.rate_limit_per_minute,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct DeadLetterJobRecord {
    id: Uuid,
    job_id: Option<Uuid>,
    queue_name: String,
    job_type: String,
    payload: Value,
    failure_reason: Option<String>,
    moved_at: DateTime<Utc>,
    retried_at: Option<DateTime<Utc>>,
}

impl From<DeadLetterJobRecord> for DeadLetterJob {
    fn from(value: DeadLetterJobRecord) -> Self {
        Self {
            id: value.id,
            job_id: value.job_id,
            queue_name: value.queue_name,
            job_type: value.job_type,
            payload: value.payload,
            failure_reason: value.failure_reason,
            moved_at: value.moved_at,
            retried_at: value.retried_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ScheduleRecord {
    id: Uuid,
    organization_id: Option<Uuid>,
    user_id: Option<Uuid>,
    job_type: String,
    name: String,
    schedule_kind: String,
    schedule_expr: String,
    payload: Value,
    is_paused: bool,
    next_run_at: Option<DateTime<Utc>>,
    last_run_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ScheduleRecord> for Schedule {
    fn from(value: ScheduleRecord) -> Self {
        Self {
            id: value.id,
            organization_id: value.organization_id,
            user_id: value.user_id,
            job_type: value.job_type,
            name: value.name,
            schedule_kind: value.schedule_kind,
            schedule_expr: value.schedule_expr,
            payload: value.payload,
            is_paused: value.is_paused,
            next_run_at: value.next_run_at,
            last_run_at: value.last_run_at,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct QueueMetricRecord {
    id: Uuid,
    queue_name: String,
    metric_name: String,
    metric_value: f64,
    recorded_at: DateTime<Utc>,
}

impl From<QueueMetricRecord> for QueueMetric {
    fn from(value: QueueMetricRecord) -> Self {
        Self {
            id: value.id,
            queue_name: value.queue_name,
            metric_name: value.metric_name,
            metric_value: value.metric_value,
            recorded_at: value.recorded_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct JobRelationsRecord {
    id: Uuid,
    job_type: String,
    status: String,
    queue_name: String,
    connector_account_id: Option<Uuid>,
    task_snapshot_id: Option<Uuid>,
    briefing_snapshot_id: Option<Uuid>,
    notification_message_id: Option<Uuid>,
    connector_label: Option<String>,
    task_snapshot_date: Option<chrono::NaiveDate>,
    briefing_snapshot_date: Option<chrono::NaiveDate>,
    notification_title: Option<String>,
}

impl From<JobRelationsRecord> for JobRelations {
    fn from(value: JobRelationsRecord) -> Self {
        Self {
            job_id: value.id,
            job_type: value.job_type,
            status: value.status,
            queue_name: value.queue_name,
            connector_account_id: value.connector_account_id,
            connector_label: value.connector_label,
            task_snapshot_id: value.task_snapshot_id,
            task_snapshot_date: value.task_snapshot_date,
            briefing_snapshot_id: value.briefing_snapshot_id,
            briefing_snapshot_date: value.briefing_snapshot_date,
            notification_message_id: value.notification_message_id,
            notification_title: value.notification_title,
        }
    }
}
