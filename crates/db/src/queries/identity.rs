pub const FIND_USER_BY_EMAIL: &str = r#"
SELECT id, email, display_name, preferred_locale, is_active
FROM users
WHERE email = $1
"#;

pub const FIND_DEFAULT_MEMBERSHIP_BY_USER_ID: &str = r#"
SELECT id, organization_id, user_id, role, is_default
FROM memberships
WHERE user_id = $1
ORDER BY is_default DESC, created_at ASC
LIMIT 1
"#;

pub const LIST_ORGANIZATIONS_FOR_USER: &str = r#"
SELECT o.id, o.slug, o.name, o.locale
FROM organizations o
JOIN memberships m ON m.organization_id = o.id
WHERE m.user_id = $1
ORDER BY o.name ASC
"#;

pub const UPSERT_USER_BY_EMAIL: &str = r#"
INSERT INTO users (email, display_name, avatar_url, preferred_locale, is_active)
VALUES ($1, $2, $3, $4, TRUE)
ON CONFLICT (email) DO UPDATE
SET
    display_name = EXCLUDED.display_name,
    avatar_url = EXCLUDED.avatar_url,
    preferred_locale = EXCLUDED.preferred_locale,
    is_active = TRUE,
    updated_at = NOW()
RETURNING id, email, display_name, preferred_locale, is_active
"#;

pub const INSERT_ORGANIZATION: &str = r#"
INSERT INTO organizations (slug, name, locale)
VALUES ($1, $2, $3)
RETURNING id, slug, name, locale
"#;

pub const INSERT_MEMBERSHIP: &str = r#"
INSERT INTO memberships (organization_id, user_id, role, is_default)
VALUES ($1, $2, $3, $4)
RETURNING id, organization_id, user_id, role, is_default
"#;

pub const UPSERT_OAUTH_IDENTITY: &str = r#"
INSERT INTO oauth_identities (
    user_id,
    provider,
    provider_user_id,
    email,
    access_token_ref,
    refresh_token_ref,
    token_expires_at
) VALUES ($1, $2, $3, $4, $5, $6, $7)
ON CONFLICT (provider, provider_user_id) DO UPDATE
SET
    user_id = EXCLUDED.user_id,
    email = EXCLUDED.email,
    access_token_ref = EXCLUDED.access_token_ref,
    refresh_token_ref = EXCLUDED.refresh_token_ref,
    token_expires_at = EXCLUDED.token_expires_at,
    updated_at = NOW()
RETURNING id, user_id, provider, provider_user_id, email
"#;

pub const INSERT_USER_SESSION: &str = r#"
INSERT INTO user_sessions (
    user_id,
    organization_id,
    session_token_hash,
    cookie_session_id,
    user_agent,
    expires_at
) VALUES ($1, $2, $3, $4, $5, $6)
RETURNING id, user_id, organization_id, session_token_hash
"#;

pub const FIND_USER_BY_ID: &str = r#"
SELECT id, email, display_name, preferred_locale, is_active
FROM users
WHERE id = $1
"#;

pub const FIND_SESSION_BY_HASH: &str = r#"
SELECT id, user_id, organization_id, session_token_hash
FROM user_sessions
WHERE session_token_hash = $1
  AND revoked_at IS NULL
  AND expires_at > NOW()
"#;

pub const FIND_MEMBERSHIP_BY_USER_AND_ORGANIZATION: &str = r#"
SELECT id, organization_id, user_id, role, is_default
FROM memberships
WHERE user_id = $1 AND organization_id = $2
LIMIT 1
"#;

pub const UPDATE_SESSION_ORGANIZATION: &str = r#"
UPDATE user_sessions
SET organization_id = $2, last_seen_at = NOW()
WHERE id = $1
RETURNING id, user_id, organization_id, session_token_hash
"#;

pub const REVOKE_SESSION_BY_HASH: &str = r#"
UPDATE user_sessions
SET revoked_at = NOW(), last_seen_at = NOW()
WHERE session_token_hash = $1
"#;
