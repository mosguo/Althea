CREATE TABLE IF NOT EXISTS assistant_definitions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    summary TEXT NOT NULL,
    work_type TEXT NOT NULL,
    capability_level TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_assistant_definitions_work_type
    ON assistant_definitions(work_type);

CREATE INDEX IF NOT EXISTS idx_assistant_definitions_capability_level
    ON assistant_definitions(capability_level);

CREATE TABLE IF NOT EXISTS assistant_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    assistant_definition_id UUID NOT NULL REFERENCES assistant_definitions(id) ON DELETE CASCADE,
    version_label TEXT NOT NULL,
    release_notes TEXT NOT NULL DEFAULT '',
    config JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (assistant_definition_id, version_label)
);

CREATE INDEX IF NOT EXISTS idx_assistant_versions_definition_id
    ON assistant_versions(assistant_definition_id);

CREATE TABLE IF NOT EXISTS assistant_instances (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    organization_id UUID REFERENCES organizations(id) ON DELETE SET NULL,
    assistant_definition_id UUID NOT NULL REFERENCES assistant_definitions(id) ON DELETE RESTRICT,
    assistant_version_id UUID NOT NULL REFERENCES assistant_versions(id) ON DELETE RESTRICT,
    display_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    settings JSONB NOT NULL DEFAULT '{}'::jsonb,
    last_used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_assistant_instances_user_id
    ON assistant_instances(user_id);

CREATE INDEX IF NOT EXISTS idx_assistant_instances_organization_id
    ON assistant_instances(organization_id);

CREATE INDEX IF NOT EXISTS idx_assistant_instances_definition_id
    ON assistant_instances(assistant_definition_id);
