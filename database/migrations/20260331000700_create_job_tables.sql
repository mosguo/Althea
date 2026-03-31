CREATE TABLE IF NOT EXISTS schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    job_type TEXT NOT NULL,
    name TEXT NOT NULL,
    schedule_kind TEXT NOT NULL DEFAULT 'cron',
    schedule_expr TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_paused BOOLEAN NOT NULL DEFAULT FALSE,
    next_run_at TIMESTAMPTZ,
    last_run_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_schedules_organization_id
    ON schedules(organization_id);

CREATE INDEX IF NOT EXISTS idx_schedules_next_run_at
    ON schedules(next_run_at);

CREATE TABLE IF NOT EXISTS jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID REFERENCES organizations(id) ON DELETE SET NULL,
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    schedule_id UUID REFERENCES schedules(id) ON DELETE SET NULL,
    connector_account_id UUID REFERENCES connector_accounts(id) ON DELETE SET NULL,
    task_snapshot_id UUID REFERENCES task_snapshots(id) ON DELETE SET NULL,
    briefing_snapshot_id UUID REFERENCES briefing_snapshots(id) ON DELETE SET NULL,
    notification_message_id UUID REFERENCES notification_messages(id) ON DELETE SET NULL,
    job_type TEXT NOT NULL,
    queue_name TEXT NOT NULL DEFAULT 'default',
    status TEXT NOT NULL DEFAULT 'queued',
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 3,
    priority INTEGER NOT NULL DEFAULT 100,
    queued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    failed_at TIMESTAMPTZ,
    error_message TEXT
);

CREATE INDEX IF NOT EXISTS idx_jobs_status
    ON jobs(status);

CREATE INDEX IF NOT EXISTS idx_jobs_schedule_id
    ON jobs(schedule_id);

CREATE INDEX IF NOT EXISTS idx_jobs_connector_account_id
    ON jobs(connector_account_id);
