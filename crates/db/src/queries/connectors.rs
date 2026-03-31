pub const LIST_CONNECTOR_ACCOUNTS_FOR_USER: &str = r#"
SELECT
    a.id,
    a.user_id,
    a.organization_id,
    a.provider,
    a.provider_account_id,
    a.label,
    a.status,
    a.last_authorized_at,
    a.revoked_at,
    a.created_at,
    a.updated_at,
    s.id AS sync_state_id,
    s.connector_account_id AS sync_connector_account_id,
    s.last_sync_started_at,
    s.last_sync_finished_at,
    s.last_sync_status,
    s.last_cursor,
    s.last_error,
    s.updated_at AS sync_updated_at
FROM connector_accounts a
LEFT JOIN connector_sync_states s ON s.connector_account_id = a.id
WHERE a.user_id = $1
ORDER BY a.updated_at DESC, a.created_at DESC
"#;

pub const FIND_CONNECTOR_ACCOUNT_BY_ID_AND_USER: &str = r#"
SELECT id, user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at, revoked_at, created_at, updated_at
FROM connector_accounts
WHERE id = $1 AND user_id = $2
"#;

pub const FIND_CONNECTOR_ACCOUNT_BY_PROVIDER_ACCOUNT: &str = r#"
SELECT id, user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at, revoked_at, created_at, updated_at
FROM connector_accounts
WHERE user_id = $1 AND provider = $2 AND provider_account_id = $3
LIMIT 1
"#;

pub const INSERT_CONNECTOR_ACCOUNT: &str = r#"
INSERT INTO connector_accounts (
    user_id,
    organization_id,
    provider,
    provider_account_id,
    label,
    status,
    last_authorized_at,
    revoked_at
) VALUES ($1, $2, $3, $4, $5, 'active', NOW(), NULL)
RETURNING id, user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at, revoked_at, created_at, updated_at
"#;

pub const UPDATE_CONNECTOR_ACCOUNT_AUTHORIZATION: &str = r#"
UPDATE connector_accounts
SET
    organization_id = $2,
    provider_account_id = $3,
    label = $4,
    status = 'active',
    last_authorized_at = NOW(),
    revoked_at = NULL,
    updated_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at, revoked_at, created_at, updated_at
"#;

pub const UPSERT_CONNECTOR_TOKEN_REF: &str = r#"
INSERT INTO connector_token_refs (
    connector_account_id,
    access_token_ref,
    refresh_token_ref,
    token_expires_at,
    scopes
) VALUES ($1, $2, $3, $4, $5)
ON CONFLICT (connector_account_id) DO UPDATE
SET
    access_token_ref = EXCLUDED.access_token_ref,
    refresh_token_ref = EXCLUDED.refresh_token_ref,
    token_expires_at = EXCLUDED.token_expires_at,
    scopes = EXCLUDED.scopes,
    updated_at = NOW()
RETURNING id, connector_account_id, access_token_ref, refresh_token_ref, token_expires_at, scopes, created_at, updated_at
"#;

pub const UPSERT_CONNECTOR_SYNC_STATE: &str = r#"
INSERT INTO connector_sync_states (
    connector_account_id,
    last_sync_status,
    last_error
) VALUES ($1, $2, $3)
ON CONFLICT (connector_account_id) DO UPDATE
SET
    last_sync_status = EXCLUDED.last_sync_status,
    last_error = EXCLUDED.last_error,
    updated_at = NOW()
RETURNING id, connector_account_id, last_sync_started_at, last_sync_finished_at, last_sync_status, last_cursor, last_error, updated_at
"#;

pub const FIND_CONNECTOR_TOKEN_REF: &str = r#"
SELECT id, connector_account_id, access_token_ref, refresh_token_ref, token_expires_at, scopes, created_at, updated_at
FROM connector_token_refs
WHERE connector_account_id = $1
"#;

pub const MARK_CONNECTOR_SYNC_STARTED: &str = r#"
INSERT INTO connector_sync_states (
    connector_account_id,
    last_sync_started_at,
    last_sync_status,
    last_error
) VALUES ($1, NOW(), 'running', NULL)
ON CONFLICT (connector_account_id) DO UPDATE
SET
    last_sync_started_at = NOW(),
    last_sync_status = 'running',
    last_error = NULL,
    updated_at = NOW()
RETURNING id, connector_account_id, last_sync_started_at, last_sync_finished_at, last_sync_status, last_cursor, last_error, updated_at
"#;

pub const MARK_CONNECTOR_SYNC_COMPLETED: &str = r#"
UPDATE connector_sync_states
SET
    last_sync_finished_at = NOW(),
    last_sync_status = $2,
    last_cursor = $3,
    last_error = $4,
    updated_at = NOW()
WHERE connector_account_id = $1
RETURNING id, connector_account_id, last_sync_started_at, last_sync_finished_at, last_sync_status, last_cursor, last_error, updated_at
"#;

pub const UPSERT_TASK_SNAPSHOT: &str = r#"
INSERT INTO task_snapshots (
    user_id,
    organization_id,
    connector_account_id,
    snapshot_date,
    payload
) VALUES ($1, $2, $3, $4, $5::jsonb)
ON CONFLICT (user_id, snapshot_date) DO UPDATE
SET
    organization_id = EXCLUDED.organization_id,
    connector_account_id = EXCLUDED.connector_account_id,
    payload = EXCLUDED.payload,
    generated_at = NOW()
RETURNING id, user_id, organization_id, connector_account_id, snapshot_date, payload, generated_at
"#;

pub const UPSERT_BRIEFING_SNAPSHOT: &str = r#"
INSERT INTO briefing_snapshots (
    user_id,
    organization_id,
    connector_account_id,
    snapshot_date,
    payload
) VALUES ($1, $2, $3, $4, $5::jsonb)
ON CONFLICT (user_id, snapshot_date) DO UPDATE
SET
    organization_id = EXCLUDED.organization_id,
    connector_account_id = EXCLUDED.connector_account_id,
    payload = EXCLUDED.payload,
    generated_at = NOW()
RETURNING id, user_id, organization_id, connector_account_id, snapshot_date, payload, generated_at
"#;

pub const FIND_LATEST_TASK_SNAPSHOT_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, connector_account_id, snapshot_date, payload, generated_at
FROM task_snapshots
WHERE user_id = $1
ORDER BY snapshot_date DESC, generated_at DESC
LIMIT 1
"#;

pub const FIND_LATEST_BRIEFING_SNAPSHOT_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, connector_account_id, snapshot_date, payload, generated_at
FROM briefing_snapshots
WHERE user_id = $1
ORDER BY snapshot_date DESC, generated_at DESC
LIMIT 1
"#;

pub const INSERT_NOTIFICATION_MESSAGE: &str = r#"
INSERT INTO notification_messages (
    user_id,
    organization_id,
    connector_account_id,
    task_snapshot_id,
    briefing_snapshot_id,
    title,
    body,
    category,
    status
) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'unread')
RETURNING id, user_id, organization_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, title, body, category, status, created_at, read_at
"#;

pub const LIST_NOTIFICATIONS_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, title, body, category, status, created_at, read_at
FROM notification_messages
WHERE user_id = $1
ORDER BY created_at DESC
LIMIT 20
"#;

pub const INSERT_AUDIT_LOG: &str = r#"
INSERT INTO audit_logs (
    organization_id,
    actor_user_id,
    action,
    subject_type,
    subject_id,
    metadata
) VALUES ($1, $2, $3, $4, $5, $6::jsonb)
RETURNING id, organization_id, actor_user_id, action, subject_type, subject_id, metadata, created_at
"#;

pub const INSERT_JOB: &str = r#"
INSERT INTO jobs (
    organization_id,
    user_id,
    connector_account_id,
    task_snapshot_id,
    briefing_snapshot_id,
    notification_message_id,
    job_type,
    queue_name,
    status,
    payload,
    attempts,
    max_attempts,
    priority,
    queued_at,
    started_at,
    finished_at
) VALUES ($1, $2, $3, $4, $5, $6, $7, 'default', $8, $9::jsonb, 1, 3, 50, NOW(), NOW(), NOW())
RETURNING id, organization_id, user_id, schedule_id, connector_account_id, task_snapshot_id, briefing_snapshot_id, notification_message_id, job_type, queue_name, status, payload, attempts, max_attempts, priority, queued_at, started_at, finished_at, failed_at, error_message
"#;

pub const REVOKE_CONNECTOR_ACCOUNT: &str = r#"
UPDATE connector_accounts
SET
    status = 'revoked',
    revoked_at = NOW(),
    updated_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at, revoked_at, created_at, updated_at
"#;

pub const CLEAR_CONNECTOR_TOKEN_REF: &str = r#"
UPDATE connector_token_refs
SET
    access_token_ref = NULL,
    refresh_token_ref = NULL,
    token_expires_at = NULL,
    scopes = '{}',
    updated_at = NOW()
WHERE connector_account_id = $1
RETURNING id, connector_account_id, access_token_ref, refresh_token_ref, token_expires_at, scopes, created_at, updated_at
"#;
