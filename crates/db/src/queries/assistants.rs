pub const LIST_ASSISTANT_DEFINITIONS: &str = r#"
SELECT id, code, name, summary, work_type, capability_level, is_active
FROM assistant_definitions
ORDER BY name ASC
"#;

pub const FIND_ASSISTANT_DEFINITION_BY_CODE: &str = r#"
SELECT id, code, name, summary, work_type, capability_level, is_active
FROM assistant_definitions
WHERE code = $1
"#;

pub const FIND_ASSISTANT_DEFINITION_BY_ID: &str = r#"
SELECT id, code, name, summary, work_type, capability_level, is_active
FROM assistant_definitions
WHERE id = $1
"#;

pub const FIND_DEFAULT_ASSISTANT_VERSION_BY_DEFINITION_ID: &str = r#"
SELECT id, assistant_definition_id, version_label, release_notes, is_default
FROM assistant_versions
WHERE assistant_definition_id = $1
ORDER BY is_default DESC, created_at DESC
LIMIT 1
"#;

pub const FIND_ASSISTANT_VERSION_BY_ID: &str = r#"
SELECT id, assistant_definition_id, version_label, release_notes, is_default
FROM assistant_versions
WHERE id = $1
"#;

pub const LIST_ASSISTANT_INSTANCES_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, assistant_definition_id, assistant_version_id, display_name, status
FROM assistant_instances
WHERE user_id = $1
ORDER BY updated_at DESC, created_at DESC
"#;

pub const INSERT_ASSISTANT_INSTANCE: &str = r#"
INSERT INTO assistant_instances (
    user_id,
    organization_id,
    assistant_definition_id,
    assistant_version_id,
    display_name,
    status,
    settings
) VALUES ($1, $2, $3, $4, $5, 'active', '{}'::jsonb)
RETURNING id, user_id, organization_id, assistant_definition_id, assistant_version_id, display_name, status
"#;

pub const FIND_ASSISTANT_INSTANCE_BY_ID_AND_USER: &str = r#"
SELECT id, user_id, organization_id, assistant_definition_id, assistant_version_id, display_name, status
FROM assistant_instances
WHERE id = $1 AND user_id = $2
"#;

pub const UPDATE_ASSISTANT_INSTANCE_VERSION: &str = r#"
UPDATE assistant_instances
SET assistant_version_id = $2, status = 'active', updated_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, assistant_definition_id, assistant_version_id, display_name, status
"#;

pub const UPDATE_ASSISTANT_INSTANCE_STATUS: &str = r#"
UPDATE assistant_instances
SET status = $2, updated_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, assistant_definition_id, assistant_version_id, display_name, status
"#;
