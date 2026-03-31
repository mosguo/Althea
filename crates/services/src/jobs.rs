use althea_core::{
    config::RuntimeConfig,
    dto::{CreateScheduleInput, EnqueueJobInput, UpdateQueueSettingsInput},
    error::{AppError, AppResult},
    model::{DeadLetterJob, Job, QueueSetting, Schedule},
};
use althea_db::repositories::jobs::JobRelations;
use althea_db::repositories::jobs::JobRepository;
use chrono::{Duration, Utc};
use reqwest::Client;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::connectors::ConnectorService;

#[derive(Debug, Clone)]
pub struct JobService {
    repo: JobRepository,
    connector_service: ConnectorService,
    runtime_config: Option<RuntimeConfig>,
    http_client: Option<Client>,
}

impl JobService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: JobRepository::new(pool.clone()),
            connector_service: ConnectorService::new(pool),
            runtime_config: None,
            http_client: None,
        }
    }

    pub fn with_runtime(mut self, config: RuntimeConfig, http_client: Client) -> Self {
        self.runtime_config = Some(config);
        self.http_client = Some(http_client);
        self
    }

    pub async fn enqueue(&self, input: EnqueueJobInput) -> AppResult<Job> {
        if input.job_type.trim().is_empty() {
            return Err(AppError::Validation("job_type is required"));
        }
        if input.queue_name.trim().is_empty() {
            return Err(AppError::Validation("queue_name is required"));
        }
        self.repo.enqueue(input).await
    }

    pub async fn list_recent(&self, queue_name: &str, limit: i64) -> AppResult<Vec<Job>> {
        self.repo.list_recent(queue_name, limit).await
    }

    pub async fn dashboard(
        &self,
        queue_name: &str,
        config: Option<&RuntimeConfig>,
    ) -> AppResult<QueueDashboardDto> {
        let settings = self.ensure_queue_settings(queue_name, config).await?;
        let jobs = self.repo.list_recent(queue_name, 10).await?;
        let mut metrics = self.repo.list_metrics(queue_name, 24).await?;

        if metrics.is_empty() {
            let queue_depth = jobs.iter().filter(|job| job.status == "queued").count() as f64;
            let processed_per_minute = self.repo.count_recent_completed(queue_name).await? as f64;
            metrics.push(
                self.repo
                    .insert_metric(queue_name, "queue_depth", queue_depth)
                    .await?,
            );
            metrics.push(
                self.repo
                    .insert_metric(queue_name, "processed_per_minute", processed_per_minute)
                    .await?,
            );
        }

        let queue_depth = jobs.iter().filter(|job| job.status == "queued").count() as i32;
        let running_jobs = jobs.iter().filter(|job| job.status == "running").count() as i32;
        let failed_jobs = jobs.iter().filter(|job| job.status == "failed").count() as i32;

        Ok(QueueDashboardDto {
            settings: QueueSettingDto::from(settings),
            cards: QueueMetricCards {
                queue_depth,
                running_jobs,
                failed_jobs,
                processed_per_minute: self.repo.count_recent_completed(queue_name).await? as i32,
            },
            metrics: metrics.into_iter().map(Into::into).collect(),
            recent_jobs: jobs.into_iter().map(Into::into).collect(),
        })
    }

    pub async fn process_next(&self, queue_name: &str) -> AppResult<Option<JobProcessResult>> {
        let settings = self.ensure_queue_settings(queue_name, None).await?;
        if settings.is_paused {
            return Ok(None);
        }

        let recent_completed = self.repo.count_recent_completed(queue_name).await?;
        if recent_completed >= i64::from(settings.rate_limit_per_minute) {
            return Ok(None);
        }

        let Some(job) = self.repo.claim_next(queue_name).await? else {
            return Ok(None);
        };

        let outcome = self.process_job(&job).await;
        let job = match outcome {
            Ok(()) => self.repo.complete(job.id).await?,
            Err(message) => {
                let failed_job = self.repo.fail(job.id, &message).await?;
                if failed_job.status == "failed" {
                    self.repo
                        .insert_dead_letter(
                            Some(failed_job.id),
                            &failed_job.queue_name,
                            &failed_job.job_type,
                            failed_job.payload.clone(),
                            failed_job.error_message.as_deref(),
                        )
                        .await?;
                }
                failed_job
            }
        };

        Ok(Some(JobProcessResult {
            job,
            processed_at: Utc::now(),
        }))
    }

    pub async fn requeue(&self, job_id: Uuid) -> AppResult<Job> {
        let Some(_job) = self.repo.find_by_id(job_id).await? else {
            return Err(AppError::NotFound("job"));
        };
        self.repo.requeue(job_id).await
    }

    pub async fn requeue_failed(&self, queue_name: &str) -> AppResult<Vec<Job>> {
        self.repo.requeue_failed(queue_name).await
    }

    pub async fn list_dead_letter(
        &self,
        queue_name: &str,
        limit: i64,
    ) -> AppResult<Vec<DeadLetterJob>> {
        self.repo.list_dead_letter(queue_name, limit).await
    }

    pub async fn job_relations(&self, job_id: Uuid) -> AppResult<Option<JobRelationsDto>> {
        Ok(self.repo.find_job_relations(job_id).await?.map(Into::into))
    }

    pub async fn create_schedule(&self, input: CreateScheduleInput) -> AppResult<Schedule> {
        if input.job_type.trim().is_empty() {
            return Err(AppError::Validation("job_type is required"));
        }
        if input.name.trim().is_empty() {
            return Err(AppError::Validation("name is required"));
        }
        if input.schedule_expr.trim().is_empty() {
            return Err(AppError::Validation("schedule_expr is required"));
        }
        self.repo.create_schedule(input).await
    }

    pub async fn list_schedules(&self, limit: i64) -> AppResult<Vec<Schedule>> {
        self.repo.list_schedules(limit).await
    }

    pub async fn poll_due_schedules(&self, limit: i64) -> AppResult<Vec<SchedulePollResult>> {
        let schedules = self.repo.list_due_schedules(limit).await?;
        let mut results = Vec::with_capacity(schedules.len());

        for schedule in schedules {
            let queue_name = schedule
                .payload
                .get("queue_name")
                .and_then(|value| value.as_str())
                .unwrap_or("default")
                .to_owned();
            let connector_account_id = schedule
                .payload
                .get("connector_account_id")
                .and_then(|value| value.as_str())
                .and_then(|value| Uuid::parse_str(value).ok());

            let job = self
                .repo
                .enqueue(EnqueueJobInput {
                    organization_id: schedule.organization_id,
                    user_id: schedule.user_id,
                    connector_account_id,
                    job_type: schedule.job_type.clone(),
                    queue_name,
                    payload: schedule.payload.clone(),
                    priority: 100,
                })
                .await?;

            let next_run_at = schedule
                .next_run_at
                .map(|current| current + Duration::hours(24))
                .or_else(|| Some(Utc::now() + Duration::hours(24)));
            let schedule = self
                .repo
                .touch_schedule_after_run(schedule.id, next_run_at)
                .await?;

            results.push(SchedulePollResult { schedule, job });
        }

        Ok(results)
    }

    pub async fn get_queue_settings(
        &self,
        queue_name: &str,
        config: Option<&RuntimeConfig>,
    ) -> AppResult<QueueSetting> {
        self.ensure_queue_settings(queue_name, config).await
    }

    pub async fn update_queue_settings(
        &self,
        queue_name: &str,
        input: UpdateQueueSettingsInput,
    ) -> AppResult<QueueSetting> {
        if input.concurrency < 1 {
            return Err(AppError::Validation("concurrency must be at least 1"));
        }
        if input.rate_limit_per_minute < 1 {
            return Err(AppError::Validation(
                "rate_limit_per_minute must be at least 1",
            ));
        }

        self.repo
            .upsert_queue_settings(
                queue_name,
                input.is_paused,
                input.concurrency,
                input.rate_limit_per_minute,
            )
            .await
    }

    async fn ensure_queue_settings(
        &self,
        queue_name: &str,
        config: Option<&RuntimeConfig>,
    ) -> AppResult<QueueSetting> {
        if let Some(settings) = self.repo.get_queue_settings(queue_name).await? {
            return Ok(settings);
        }

        let concurrency = config.map(|cfg| cfg.worker_concurrency).unwrap_or(2);
        let rate_limit_per_minute = config
            .map(|cfg| cfg.queue_rate_limit_per_minute)
            .unwrap_or(30);
        self.repo
            .upsert_queue_settings(queue_name, false, concurrency, rate_limit_per_minute)
            .await
    }

    async fn process_job(&self, job: &Job) -> Result<(), String> {
        if job
            .payload
            .get("force_fail")
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
        {
            return Err("forced failure requested by job payload".to_owned());
        }

        match job.job_type.as_str() {
            "connector_sync" => {
                let connector_account_id = job
                    .connector_account_id
                    .or_else(|| {
                        job.payload
                            .get("connector_account_id")
                            .and_then(|value| value.as_str())
                            .and_then(|value| Uuid::parse_str(value).ok())
                    })
                    .ok_or_else(|| "connector_sync job requires connector_account_id".to_owned())?;
                let user_id = job
                    .user_id
                    .ok_or_else(|| "connector_sync job requires user_id".to_owned())?;

                self.connector_service
                    .sync_account(
                        self.runtime_config.as_ref().ok_or_else(|| {
                            "connector_sync job requires runtime config".to_owned()
                        })?,
                        self.http_client.as_ref().ok_or_else(|| {
                            "connector_sync job requires http client".to_owned()
                        })?,
                        connector_account_id,
                        user_id,
                    )
                    .await
                    .map(|_| ())
                    .map_err(|err| err.to_string())
            }
            "snapshot_refresh" | "notification_dispatch" | "memory_compaction" => Ok(()),
            other => Err(format!("job type '{other}' is not supported yet")),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct JobProcessResult {
    pub job: Job,
    pub processed_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SchedulePollResult {
    pub schedule: Schedule,
    pub job: Job,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueDashboardDto {
    pub settings: QueueSettingDto,
    pub cards: QueueMetricCards,
    pub metrics: Vec<QueueMetricDto>,
    pub recent_jobs: Vec<JobDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueMetricCards {
    pub queue_depth: i32,
    pub running_jobs: i32,
    pub failed_jobs: i32,
    pub processed_per_minute: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueMetricDto {
    pub metric_name: String,
    pub metric_value: f64,
    pub recorded_at: chrono::DateTime<Utc>,
}

impl From<althea_core::model::QueueMetric> for QueueMetricDto {
    fn from(value: althea_core::model::QueueMetric) -> Self {
        Self {
            metric_name: value.metric_name,
            metric_value: value.metric_value,
            recorded_at: value.recorded_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueSettingDto {
    pub queue_name: String,
    pub is_paused: bool,
    pub concurrency: i32,
    pub rate_limit_per_minute: i32,
}

impl From<QueueSetting> for QueueSettingDto {
    fn from(value: QueueSetting) -> Self {
        Self {
            queue_name: value.queue_name,
            is_paused: value.is_paused,
            concurrency: value.concurrency,
            rate_limit_per_minute: value.rate_limit_per_minute,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct JobDto {
    pub id: Uuid,
    pub job_type: String,
    pub status: String,
    pub queue_name: String,
    pub attempts: i32,
    pub priority: i32,
    pub queued_at: chrono::DateTime<Utc>,
    pub finished_at: Option<chrono::DateTime<Utc>>,
}

impl From<Job> for JobDto {
    fn from(value: Job) -> Self {
        Self {
            id: value.id,
            job_type: value.job_type,
            status: value.status,
            queue_name: value.queue_name,
            attempts: value.attempts,
            priority: value.priority,
            queued_at: value.queued_at,
            finished_at: value.finished_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct JobRelationsDto {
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

impl From<JobRelations> for JobRelationsDto {
    fn from(value: JobRelations) -> Self {
        Self {
            job_id: value.job_id,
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
