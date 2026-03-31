pub const INSERT_JOB: &str = r#"
INSERT INTO jobs (
    organization_id,
    user_id,
    connector_account_id,
    job_type,
    queue_name,
    status,
    payload,
    attempts,
    max_attempts,
    priority
) VALUES ($1, $2, $3, $4, $5, 'queued', $6::jsonb, 0, 3, $7)
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const LIST_RECENT_JOBS: &str = r#"
SELECT id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
FROM jobs
WHERE queue_name = $1
ORDER BY queued_at DESC
LIMIT $2
"#;

pub const FIND_JOB_BY_ID: &str = r#"
SELECT id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
FROM jobs
WHERE id = $1
"#;

pub const CLAIM_NEXT_JOB: &str = r#"
WITH next_job AS (
    SELECT id
    FROM jobs
    WHERE queue_name = $1
      AND status = 'queued'
    ORDER BY priority ASC, queued_at ASC
    LIMIT 1
    FOR UPDATE SKIP LOCKED
)
UPDATE jobs
SET
    status = 'running',
    started_at = NOW(),
    attempts = attempts + 1
FROM next_job
WHERE jobs.id = next_job.id
RETURNING jobs.id, jobs.organization_id, jobs.user_id, jobs.schedule_id, jobs.connector_account_id, jobs.task_snapshot_id, jobs.briefing_snapshot_id, jobs.notification_message_id, jobs.job_type, jobs.queue_name, jobs.status, jobs.payload, jobs.attempts, jobs.max_attempts, jobs.priority, jobs.queued_at, jobs.started_at, jobs.finished_at, jobs.failed_at, jobs.error_message
"#;

pub const COMPLETE_JOB: &str = r#"
UPDATE jobs
SET
    status = 'completed',
    finished_at = NOW(),
    error_message = NULL
WHERE id = $1
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const FAIL_JOB: &str = r#"
UPDATE jobs
SET
    status = CASE WHEN attempts >= max_attempts THEN 'failed' ELSE 'queued' END,
    failed_at = NOW(),
    error_message = $2
WHERE id = $1
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const REQUEUE_JOB: &str = r#"
UPDATE jobs
SET
    status = 'queued',
    error_message = NULL,
    failed_at = NULL,
    started_at = NULL,
    finished_at = NULL
WHERE id = $1
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const REQUEUE_FAILED_JOBS: &str = r#"
UPDATE jobs
SET
    status = 'queued',
    error_message = NULL,
    failed_at = NULL,
    started_at = NULL,
    finished_at = NULL
WHERE queue_name = $1
  AND status = 'failed'
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const GET_QUEUE_SETTINGS: &str = r#"
SELECT queue_name, is_paused, concurrency, rate_limit_per_minute, updated_at
FROM queue_settings
WHERE queue_name = $1
"#;

pub const UPSERT_QUEUE_SETTINGS: &str = r#"
INSERT INTO queue_settings (queue_name, is_paused, concurrency, rate_limit_per_minute)
VALUES ($1, $2, $3, $4)
ON CONFLICT (queue_name) DO UPDATE
SET
    is_paused = EXCLUDED.is_paused,
    concurrency = EXCLUDED.concurrency,
    rate_limit_per_minute = EXCLUDED.rate_limit_per_minute,
    updated_at = NOW()
RETURNING queue_name, is_paused, concurrency, rate_limit_per_minute, updated_at
"#;

pub const COUNT_RECENT_COMPLETED_JOBS: &str = r#"
SELECT COUNT(*) AS value
FROM jobs
WHERE queue_name = $1
  AND status = 'completed'
  AND finished_at >= NOW() - INTERVAL '1 minute'
"#;

pub const INSERT_DEAD_LETTER_JOB: &str = r#"
INSERT INTO dead_letter_jobs (
    job_id,
    queue_name,
    job_type,
    payload,
    failure_reason
) VALUES ($1, $2, $3, $4::jsonb, $5)
RETURNING id, job_id, queue_name, job_type, payload, failure_reason, moved_at, retried_at
"#;

pub const LIST_DEAD_LETTER_JOBS: &str = r#"
SELECT id, job_id, queue_name, job_type, payload, failure_reason, moved_at, retried_at
FROM dead_letter_jobs
WHERE queue_name = $1
ORDER BY moved_at DESC
LIMIT $2
"#;

pub const MARK_DEAD_LETTER_RETRIED: &str = r#"
UPDATE dead_letter_jobs
SET retried_at = NOW()
WHERE id = $1
RETURNING id, job_id, queue_name, job_type, payload, failure_reason, moved_at, retried_at
"#;

pub const INSERT_SCHEDULE: &str = r#"
INSERT INTO schedules (
    organization_id,
    user_id,
    job_type,
    name,
    schedule_kind,
    schedule_expr,
    payload,
    next_run_at
) VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb, $8)
RETURNING id, organization_id, user_id, job_type, name, schedule_kind, schedule_expr, payload, is_paused, next_run_at, last_run_at, created_at, updated_at
"#;

pub const LIST_SCHEDULES: &str = r#"
SELECT id, organization_id, user_id, job_type, name, schedule_kind, schedule_expr, payload, is_paused, next_run_at, last_run_at, created_at, updated_at
FROM schedules
ORDER BY created_at DESC
LIMIT $1
"#;

pub const LIST_DUE_SCHEDULES: &str = r#"
SELECT id, organization_id, user_id, job_type, name, schedule_kind, schedule_expr, payload, is_paused, next_run_at, last_run_at, created_at, updated_at
FROM schedules
WHERE is_paused = FALSE
  AND next_run_at IS NOT NULL
  AND next_run_at <= NOW()
ORDER BY next_run_at ASC
LIMIT $1
"#;

pub const TOUCH_SCHEDULE_AFTER_RUN: &str = r#"
UPDATE schedules
SET
    last_run_at = NOW(),
    next_run_at = $2,
    updated_at = NOW()
WHERE id = $1
RETURNING id, organization_id, user_id, job_type, name, schedule_kind, schedule_expr, payload, is_paused, next_run_at, last_run_at, created_at, updated_at
"#;

pub const LIST_QUEUE_METRICS: &str = r#"
SELECT id, queue_name, metric_name, metric_value, recorded_at
FROM queue_metrics
WHERE queue_name = $1
ORDER BY recorded_at DESC
LIMIT $2
"#;

pub const INSERT_QUEUE_METRIC: &str = r#"
INSERT INTO queue_metrics (queue_name, metric_name, metric_value, recorded_at)
VALUES ($1, $2, $3, NOW())
RETURNING id, queue_name, metric_name, metric_value, recorded_at
"#;

pub const FIND_JOB_RELATIONS: &str = r#"
SELECT
    j.id,
    j.job_type,
    j.status,
    j.queue_name,
    j.connector_account_id,
    j.task_snapshot_id,
    j.briefing_snapshot_id,
    j.notification_message_id,
    ca.label AS connector_label,
    ts.snapshot_date AS task_snapshot_date,
    bs.snapshot_date AS briefing_snapshot_date,
    nm.title AS notification_title
FROM jobs j
LEFT JOIN connector_accounts ca ON ca.id = j.connector_account_id
LEFT JOIN task_snapshots ts ON ts.id = j.task_snapshot_id
LEFT JOIN briefing_snapshots bs ON bs.id = j.briefing_snapshot_id
LEFT JOIN notification_messages nm ON nm.id = j.notification_message_id
WHERE j.id = $1
"#;

pub const COUNT_JOBS_BY_STATUS: &str = r#"
SELECT COUNT(*) AS value
FROM jobs
WHERE queue_name = $1
  AND status = $2
"#;
