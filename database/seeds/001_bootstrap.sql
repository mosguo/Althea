INSERT INTO organizations (slug, name, locale)
VALUES ('althea-demo', 'Althea Demo Organization', 'zh-TW')
ON CONFLICT (slug) DO UPDATE
SET
    name = EXCLUDED.name,
    locale = EXCLUDED.locale;

INSERT INTO users (email, display_name, preferred_locale)
VALUES ('demo@althea.local', 'Althea Demo User', 'zh-TW')
ON CONFLICT (email) DO UPDATE
SET
    display_name = EXCLUDED.display_name,
    preferred_locale = EXCLUDED.preferred_locale;

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO memberships (organization_id, user_id, role, is_default)
SELECT org_row.id, user_row.id, 'owner', TRUE
FROM org_row, user_row
ON CONFLICT (organization_id, user_id) DO UPDATE
SET
    role = EXCLUDED.role,
    is_default = EXCLUDED.is_default;

INSERT INTO assistant_definitions (code, name, summary, work_type, capability_level)
VALUES
    ('mail-brief', 'Mail Brief', 'Summarizes inbox activity for knowledge workers.', 'mail_triage', 'starter'),
    ('daily-briefing', 'Daily Briefing', 'Prepares daily priorities and updates.', 'daily_briefing', 'advanced')
ON CONFLICT (code) DO UPDATE
SET
    name = EXCLUDED.name,
    summary = EXCLUDED.summary,
    work_type = EXCLUDED.work_type,
    capability_level = EXCLUDED.capability_level;

WITH definitions AS (
    SELECT id, code FROM assistant_definitions
)
INSERT INTO assistant_versions (assistant_definition_id, version_label, release_notes, config, is_default)
SELECT
    definitions.id,
    'v1',
    'Initial Althea MVP seed version.',
    jsonb_build_object('demo', true, 'code', definitions.code),
    TRUE
FROM definitions
ON CONFLICT (assistant_definition_id, version_label) DO UPDATE
SET
    release_notes = EXCLUDED.release_notes,
    config = EXCLUDED.config,
    is_default = EXCLUDED.is_default;

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
mail_assistant AS (
    SELECT d.id AS definition_id, v.id AS version_id
    FROM assistant_definitions d
    JOIN assistant_versions v ON v.assistant_definition_id = d.id
    WHERE d.code = 'mail-brief' AND v.version_label = 'v1'
)
INSERT INTO assistant_instances (
    user_id,
    organization_id,
    assistant_definition_id,
    assistant_version_id,
    display_name,
    status,
    settings
)
SELECT
    user_row.id,
    org_row.id,
    mail_assistant.definition_id,
    mail_assistant.version_id,
    'Executive Mail Brief',
    'active',
    '{"demo": true, "source": "seed"}'::jsonb
FROM user_row, org_row, mail_assistant
WHERE NOT EXISTS (
    SELECT 1
    FROM assistant_instances
    WHERE display_name = 'Executive Mail Brief'
);

INSERT INTO notification_channels (code, name)
VALUES
    ('inbox', 'In-App Inbox'),
    ('email', 'Email')
ON CONFLICT (code) DO UPDATE
SET
    name = EXCLUDED.name;

WITH user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
channel_row AS (
    SELECT id FROM notification_channels WHERE code = 'inbox'
)
INSERT INTO notification_preferences (user_id, channel_id, is_enabled, frequency)
SELECT user_row.id, channel_row.id, TRUE, 'instant'
FROM user_row, channel_row
ON CONFLICT (user_id, channel_id) DO UPDATE
SET
    is_enabled = EXCLUDED.is_enabled,
    frequency = EXCLUDED.frequency;

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
assistant_row AS (
    SELECT id FROM assistant_instances WHERE display_name = 'Executive Mail Brief'
)
INSERT INTO conversations (user_id, organization_id, assistant_instance_id, title, status)
SELECT user_row.id, org_row.id, assistant_row.id, 'Monday Executive Sync', 'active'
FROM user_row, org_row, assistant_row
WHERE NOT EXISTS (
    SELECT 1 FROM conversations WHERE title = 'Monday Executive Sync'
);

WITH conversation_row AS (
    SELECT id FROM conversations WHERE title = 'Monday Executive Sync'
)
INSERT INTO conversation_events (conversation_id, actor_type, event_type, sequence_no, content)
SELECT
    conversation_row.id,
    'user',
    'user_message',
    1,
    '{"text": "Please summarize my priorities for today."}'::jsonb
FROM conversation_row
WHERE NOT EXISTS (
    SELECT 1 FROM conversation_events WHERE conversation_id = conversation_row.id AND sequence_no = 1
);

WITH conversation_row AS (
    SELECT id FROM conversations WHERE title = 'Monday Executive Sync'
)
INSERT INTO conversation_events (conversation_id, actor_type, event_type, sequence_no, content)
SELECT
    conversation_row.id,
    'assistant',
    'assistant_message',
    2,
    '{"text": "You have three follow-ups, one blocker, and one morning briefing to review."}'::jsonb
FROM conversation_row
WHERE NOT EXISTS (
    SELECT 1 FROM conversation_events WHERE conversation_id = conversation_row.id AND sequence_no = 2
);

WITH conversation_row AS (
    SELECT id FROM conversations WHERE title = 'Monday Executive Sync'
)
INSERT INTO conversation_summaries (conversation_id, summary, summary_version)
SELECT
    conversation_row.id,
    'The user asked for a daily priority summary and received a short executive overview.',
    1
FROM conversation_row
ON CONFLICT (conversation_id) DO UPDATE
SET
    summary = EXCLUDED.summary,
    summary_version = EXCLUDED.summary_version;

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
conversation_row AS (
    SELECT id FROM conversations WHERE title = 'Monday Executive Sync'
)
INSERT INTO memories (user_id, organization_id, conversation_id, memory_key, memory_text, source, importance, status)
SELECT
    user_row.id,
    org_row.id,
    conversation_row.id,
    'daily-priority-style',
    'User prefers concise executive summaries with blockers highlighted first.',
    'conversation',
    3,
    'active'
FROM user_row, org_row, conversation_row
ON CONFLICT (user_id, memory_key) DO UPDATE
SET
    memory_text = EXCLUDED.memory_text,
    importance = EXCLUDED.importance,
    status = EXCLUDED.status,
    updated_at = NOW();

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO connector_accounts (user_id, organization_id, provider, provider_account_id, label, status, last_authorized_at)
SELECT
    user_row.id,
    org_row.id,
    'gmail',
    'demo-gmail-account',
    'Executive Gmail',
    'active',
    NOW()
FROM user_row, org_row
WHERE NOT EXISTS (
    SELECT 1 FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
);

WITH connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO connector_token_refs (connector_account_id, access_token_ref, refresh_token_ref, scopes)
SELECT
    connector_row.id,
    'demo-access-token-ref',
    'demo-refresh-token-ref',
    ARRAY['gmail.readonly', 'profile']
FROM connector_row
ON CONFLICT (connector_account_id) DO UPDATE
SET
    access_token_ref = EXCLUDED.access_token_ref,
    refresh_token_ref = EXCLUDED.refresh_token_ref,
    scopes = EXCLUDED.scopes,
    updated_at = NOW();

WITH connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO connector_sync_states (
    connector_account_id,
    last_sync_started_at,
    last_sync_finished_at,
    last_sync_status,
    last_cursor
)
SELECT
    connector_row.id,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '9 minutes',
    'success',
    'seed-cursor-1'
FROM connector_row
ON CONFLICT (connector_account_id) DO UPDATE
SET
    last_sync_started_at = EXCLUDED.last_sync_started_at,
    last_sync_finished_at = EXCLUDED.last_sync_finished_at,
    last_sync_status = EXCLUDED.last_sync_status,
    last_cursor = EXCLUDED.last_cursor,
    updated_at = NOW();

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO task_snapshots (user_id, organization_id, connector_account_id, snapshot_date, payload)
SELECT
    user_row.id,
    org_row.id,
    connector_row.id,
    CURRENT_DATE,
    '{"tasks": [{"title": "Reply to finance team"}, {"title": "Review product risks"}]}'::jsonb
FROM user_row, org_row, connector_row
ON CONFLICT (user_id, snapshot_date) DO UPDATE
SET
    payload = EXCLUDED.payload,
    generated_at = NOW();

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO briefing_snapshots (user_id, organization_id, connector_account_id, snapshot_date, payload)
SELECT
    user_row.id,
    org_row.id,
    connector_row.id,
    CURRENT_DATE,
    '{"briefing": "Three priorities, one blocker, and one message that needs escalation."}'::jsonb
FROM user_row, org_row, connector_row
ON CONFLICT (user_id, snapshot_date) DO UPDATE
SET
    payload = EXCLUDED.payload,
    generated_at = NOW();

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
),
task_row AS (
    SELECT id FROM task_snapshots WHERE snapshot_date = CURRENT_DATE
),
briefing_row AS (
    SELECT id FROM briefing_snapshots WHERE snapshot_date = CURRENT_DATE
)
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
)
SELECT
    user_row.id,
    org_row.id,
    connector_row.id,
    task_row.id,
    briefing_row.id,
    'Morning briefing is ready',
    'Your inbox sync completed and generated today''s executive summary.',
    'briefing',
    'unread'
FROM user_row, org_row, connector_row, task_row, briefing_row
WHERE NOT EXISTS (
    SELECT 1 FROM notification_messages WHERE title = 'Morning briefing is ready'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
)
INSERT INTO policies (organization_id, code, name, policy_type, rule, is_active)
SELECT
    org_row.id,
    'mail-sync-approval',
    'Mail Sync Approval Policy',
    'approval',
    '{"requires_manager_approval": true}'::jsonb,
    TRUE
FROM org_row
ON CONFLICT (code) DO UPDATE
SET
    name = EXCLUDED.name,
    policy_type = EXCLUDED.policy_type,
    rule = EXCLUDED.rule,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

WITH policy_row AS (
    SELECT id FROM policies WHERE code = 'mail-sync-approval'
)
INSERT INTO tool_policies (policy_id, tool_name, action, effect)
SELECT
    policy_row.id,
    'gmail-sync',
    'connector.sync',
    'allow'
FROM policy_row
WHERE NOT EXISTS (
    SELECT 1 FROM tool_policies WHERE policy_id = policy_row.id AND tool_name = 'gmail-sync' AND action = 'connector.sync'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
)
INSERT INTO policies (organization_id, code, name, policy_type, rule, is_active)
SELECT
    org_row.id,
    'notification-dispatch-window',
    'Notification Dispatch Window',
    'operations',
    '{"quiet_hours_start": "20:00", "quiet_hours_end": "07:00", "channel": "inbox"}'::jsonb,
    TRUE
FROM org_row
ON CONFLICT (code) DO UPDATE
SET
    name = EXCLUDED.name,
    policy_type = EXCLUDED.policy_type,
    rule = EXCLUDED.rule,
    is_active = EXCLUDED.is_active,
    updated_at = NOW();

WITH policy_row AS (
    SELECT id FROM policies WHERE code = 'notification-dispatch-window'
)
INSERT INTO tool_policies (policy_id, tool_name, action, effect)
SELECT
    policy_row.id,
    'notification-dispatch',
    'notification.dispatch',
    'allow'
FROM policy_row
WHERE NOT EXISTS (
    SELECT 1
    FROM tool_policies
    WHERE policy_id = policy_row.id
      AND tool_name = 'notification-dispatch'
      AND action = 'notification.dispatch'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO approval_records (
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    status,
    reason
)
SELECT
    org_row.id,
    user_row.id,
    user_row.id,
    'connector_sync',
    'approved',
    'Seeded approval for demo sync flows.'
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM approval_records WHERE subject_type = 'connector_sync'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO approval_records (
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason
)
SELECT
    org_row.id,
    user_row.id,
    user_row.id,
    'connector_access_scope',
    connector_row.id,
    'pending',
    'Awaiting review before expanding Gmail sync into broader mailbox scope.'
FROM org_row, user_row, connector_row
WHERE NOT EXISTS (
    SELECT 1 FROM approval_records WHERE subject_type = 'connector_access_scope'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO approval_records (
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    status,
    reason,
    decided_at
)
SELECT
    org_row.id,
    user_row.id,
    user_row.id,
    'snapshot_refresh',
    'rejected',
    'Rejected because the refresh window overlapped with leadership review time.',
    NOW() - INTERVAL '2 hours'
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM approval_records WHERE subject_type = 'snapshot_refresh'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO audit_logs (organization_id, actor_user_id, action, subject_type, metadata)
SELECT
    org_row.id,
    user_row.id,
    'seed.bootstrap',
    'system',
    '{"phase": "P2", "source": "bootstrap"}'::jsonb
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM audit_logs WHERE action = 'seed.bootstrap'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
)
INSERT INTO audit_logs (organization_id, actor_user_id, action, subject_type, subject_id, metadata)
SELECT
    org_row.id,
    user_row.id,
    'approval.requested',
    'approval_record',
    connector_row.id,
    '{"subject_type": "connector_access_scope", "status": "pending", "source": "seed"}'::jsonb
FROM org_row, user_row, connector_row
WHERE NOT EXISTS (
    SELECT 1 FROM audit_logs WHERE action = 'approval.requested'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO audit_logs (organization_id, actor_user_id, action, subject_type, metadata)
SELECT
    org_row.id,
    user_row.id,
    'approval.rejected',
    'approval_record',
    '{"subject_type": "snapshot_refresh", "status": "rejected", "source": "seed"}'::jsonb
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM audit_logs WHERE action = 'approval.rejected'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO audit_logs (organization_id, actor_user_id, action, subject_type, metadata)
SELECT
    org_row.id,
    user_row.id,
    'scheduler.tick',
    'schedule',
    '{"queue_name": "default", "status": "healthy", "source": "seed"}'::jsonb
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM audit_logs WHERE action = 'scheduler.tick'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
)
INSERT INTO schedules (organization_id, user_id, job_type, name, schedule_kind, schedule_expr, payload, next_run_at)
SELECT
    org_row.id,
    user_row.id,
    'connector_sync',
    'Morning Gmail Sync',
    'cron',
    '0 8 * * 1-5',
    '{"connector": "gmail"}'::jsonb,
    NOW() + INTERVAL '1 hour'
FROM org_row, user_row
WHERE NOT EXISTS (
    SELECT 1 FROM schedules WHERE name = 'Morning Gmail Sync'
);

WITH org_row AS (
    SELECT id FROM organizations WHERE slug = 'althea-demo'
),
user_row AS (
    SELECT id FROM users WHERE email = 'demo@althea.local'
),
schedule_row AS (
    SELECT id FROM schedules WHERE name = 'Morning Gmail Sync'
),
connector_row AS (
    SELECT id FROM connector_accounts WHERE provider = 'gmail' AND label = 'Executive Gmail'
),
task_row AS (
    SELECT id FROM task_snapshots WHERE snapshot_date = CURRENT_DATE
),
briefing_row AS (
    SELECT id FROM briefing_snapshots WHERE snapshot_date = CURRENT_DATE
),
notification_row AS (
    SELECT id FROM notification_messages WHERE title = 'Morning briefing is ready'
)
INSERT INTO jobs (
    organization_id,
    user_id,
    schedule_id,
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
)
SELECT
    org_row.id,
    user_row.id,
    schedule_row.id,
    connector_row.id,
    task_row.id,
    briefing_row.id,
    notification_row.id,
    'connector_sync',
    'default',
    'completed',
    '{"seed": true, "provider": "gmail"}'::jsonb,
    1,
    3,
    50,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '9 minutes',
    NOW() - INTERVAL '8 minutes'
FROM org_row, user_row, schedule_row, connector_row, task_row, briefing_row, notification_row
WHERE NOT EXISTS (
    SELECT 1 FROM jobs WHERE job_type = 'connector_sync' AND status = 'completed'
);

INSERT INTO queue_metrics (queue_name, metric_name, metric_value, recorded_at)
VALUES
    ('default', 'processed_per_minute', 4, NOW() - INTERVAL '5 minutes'),
    ('default', 'queue_depth', 1, NOW()),
    ('default', 'failed_jobs', 1, NOW() - INTERVAL '2 minutes'),
    ('default', 'running_jobs', 0, NOW() - INTERVAL '1 minutes')
ON CONFLICT DO NOTHING;

INSERT INTO queue_settings (queue_name, is_paused, concurrency, rate_limit_per_minute)
VALUES ('default', FALSE, 2, 30)
ON CONFLICT (queue_name) DO UPDATE
SET
    is_paused = EXCLUDED.is_paused,
    concurrency = EXCLUDED.concurrency,
    rate_limit_per_minute = EXCLUDED.rate_limit_per_minute,
    updated_at = NOW();

INSERT INTO dead_letter_jobs (queue_name, job_type, payload, failure_reason)
SELECT
    'default',
    'notification_dispatch',
    '{"seed": true}'::jsonb,
    'Demo dead-letter example for admin screens.'
WHERE NOT EXISTS (
    SELECT 1 FROM dead_letter_jobs WHERE job_type = 'notification_dispatch'
);
