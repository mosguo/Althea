pub const LIST_CONVERSATIONS_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, assistant_instance_id, title, status, created_at, updated_at
FROM conversations
WHERE user_id = $1
ORDER BY updated_at DESC, created_at DESC
"#;

pub const FIND_CONVERSATION_BY_ID_AND_USER: &str = r#"
SELECT id, user_id, organization_id, assistant_instance_id, title, status, created_at, updated_at
FROM conversations
WHERE id = $1 AND user_id = $2
"#;

pub const INSERT_CONVERSATION: &str = r#"
INSERT INTO conversations (
    user_id,
    organization_id,
    assistant_instance_id,
    title,
    status
) VALUES ($1, $2, $3, $4, 'active')
RETURNING id, user_id, organization_id, assistant_instance_id, title, status, created_at, updated_at
"#;

pub const LIST_EVENTS_FOR_CONVERSATION: &str = r#"
SELECT id, conversation_id, actor_type, actor_id, event_type, sequence_no, content, created_at
FROM conversation_events
WHERE conversation_id = $1
ORDER BY sequence_no ASC, created_at ASC
"#;

pub const FIND_SUMMARY_FOR_CONVERSATION: &str = r#"
SELECT id, conversation_id, summary, summary_version, generated_at, updated_at
FROM conversation_summaries
WHERE conversation_id = $1
"#;

pub const UPSERT_SUMMARY_FOR_CONVERSATION: &str = r#"
INSERT INTO conversation_summaries (
    conversation_id,
    summary,
    summary_version
) VALUES (
    $1,
    $2,
    COALESCE((SELECT summary_version + 1 FROM conversation_summaries WHERE conversation_id = $1), 1)
)
ON CONFLICT (conversation_id) DO UPDATE
SET
    summary = EXCLUDED.summary,
    summary_version = conversation_summaries.summary_version + 1,
    generated_at = NOW(),
    updated_at = NOW()
RETURNING id, conversation_id, summary, summary_version, generated_at, updated_at
"#;

pub const LIST_MEMORIES_FOR_USER: &str = r#"
SELECT id, user_id, organization_id, conversation_id, memory_key, memory_text, source, importance, status, created_at, updated_at
FROM memories
WHERE user_id = $1
ORDER BY importance DESC, updated_at DESC, created_at DESC
"#;

pub const UPSERT_MEMORY: &str = r#"
INSERT INTO memories (
    user_id,
    organization_id,
    conversation_id,
    memory_key,
    memory_text,
    source,
    importance,
    status
) VALUES ($1, $2, $3, $4, $5, $6, $7, 'active')
ON CONFLICT (user_id, memory_key) DO UPDATE
SET
    organization_id = EXCLUDED.organization_id,
    conversation_id = EXCLUDED.conversation_id,
    memory_text = EXCLUDED.memory_text,
    source = EXCLUDED.source,
    importance = EXCLUDED.importance,
    status = 'active',
    updated_at = NOW()
RETURNING id, user_id, organization_id, conversation_id, memory_key, memory_text, source, importance, status, created_at, updated_at
"#;

pub const INSERT_EVENT: &str = r#"
INSERT INTO conversation_events (
    conversation_id,
    actor_type,
    actor_id,
    event_type,
    sequence_no,
    content
)
SELECT
    $1,
    $2,
    $3,
    $4,
    COALESCE(MAX(sequence_no), 0) + 1,
    $5::jsonb
FROM conversation_events
WHERE conversation_id = $1
RETURNING id, conversation_id, actor_type, actor_id, event_type, sequence_no, content, created_at
"#;

pub const TOUCH_CONVERSATION: &str = r#"
UPDATE conversations
SET updated_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, assistant_instance_id, title, status, created_at, updated_at
"#;
