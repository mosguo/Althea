pub const LIST_APPROVALS: &str = r#"
SELECT
    id,
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason,
    decided_at,
    created_at,
    updated_at
FROM approval_records
WHERE organization_id = $1
  AND ($2::text IS NULL OR status = $2)
ORDER BY created_at DESC
LIMIT $3
"#;

pub const FIND_APPROVAL_BY_ID: &str = r#"
SELECT
    id,
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason,
    decided_at,
    created_at,
    updated_at
FROM approval_records
WHERE id = $1
"#;

pub const INSERT_APPROVAL: &str = r#"
INSERT INTO approval_records (
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason
) VALUES ($1, $2, $3, $4, $5, 'pending', $6)
RETURNING
    id,
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason,
    decided_at,
    created_at,
    updated_at
"#;

pub const DECIDE_APPROVAL: &str = r#"
UPDATE approval_records
SET
    status = $2,
    reason = COALESCE($3, reason),
    decided_at = NOW(),
    updated_at = NOW()
WHERE id = $1
RETURNING
    id,
    organization_id,
    user_id,
    requested_by_user_id,
    subject_type,
    subject_id,
    status,
    reason,
    decided_at,
    created_at,
    updated_at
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
RETURNING
    id,
    organization_id,
    actor_user_id,
    action,
    subject_type,
    subject_id,
    metadata,
    created_at
"#;

pub const LIST_AUDIT_LOGS: &str = r#"
SELECT
    id,
    organization_id,
    actor_user_id,
    action,
    subject_type,
    subject_id,
    metadata,
    created_at
FROM audit_logs
WHERE organization_id = $1
ORDER BY created_at DESC
LIMIT $2
"#;

pub const COUNT_APPROVALS_BY_STATUS: &str = r#"
SELECT COUNT(*) AS value
FROM approval_records
WHERE organization_id = $1
  AND status = $2
"#;

pub const COUNT_UNREAD_NOTIFICATIONS: &str = r#"
SELECT COUNT(*) AS value
FROM notification_messages
WHERE organization_id = $1
  AND status = 'unread'
"#;

pub const COUNT_ACTIVE_CONNECTORS: &str = r#"
SELECT COUNT(*) AS value
FROM connector_accounts
WHERE organization_id = $1
  AND status = 'active'
"#;
