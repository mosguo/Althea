use althea_core::{
    config::RuntimeConfig,
    dto::AuthContextDto,
    error::{AppError, AppResult},
    model::{OAuthIdentity, Organization, User, UserSession},
};
use althea_db::repositories::identity::IdentityRepository;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use url::Url;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct IdentityService {
    repo: IdentityRepository,
}

impl IdentityService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: IdentityRepository::new(pool),
        }
    }

    pub async fn get_auth_context_by_email(
        &self,
        email: &str,
    ) -> AppResult<Option<AuthContextDto>> {
        self.repo.build_auth_context(email).await
    }

    pub fn list_oauth_providers(&self, config: &RuntimeConfig) -> Vec<OAuthProviderDescriptor> {
        vec![
            OAuthProviderDescriptor {
                provider: "google".to_owned(),
                display_name: "Google".to_owned(),
                enabled: config.google_client_id.is_some()
                    && config.google_client_secret.is_some()
                    && config.google_redirect_uri.is_some(),
            },
            OAuthProviderDescriptor {
                provider: "microsoft".to_owned(),
                display_name: "Microsoft".to_owned(),
                enabled: false,
            },
            OAuthProviderDescriptor {
                provider: "wechat".to_owned(),
                display_name: "WeChat".to_owned(),
                enabled: false,
            },
            OAuthProviderDescriptor {
                provider: "twitter".to_owned(),
                display_name: "Twitter".to_owned(),
                enabled: false,
            },
        ]
    }

    pub fn build_google_authorization_url(
        &self,
        config: &RuntimeConfig,
        frontend_redirect: Option<&str>,
    ) -> AppResult<String> {
        let client_id = config
            .google_client_id
            .as_deref()
            .ok_or(AppError::Validation("google oauth is not configured"))?;
        let redirect_uri = config
            .google_redirect_uri
            .as_deref()
            .ok_or(AppError::Validation(
                "google redirect uri is not configured",
            ))?;
        let state = self.sign_state(
            config,
            "google",
            frontend_redirect.unwrap_or(&config.frontend_url),
        )?;

        let mut url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth")
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("access_type", "offline")
            .append_pair("prompt", "consent")
            .append_pair("state", &state);

        Ok(url.to_string())
    }

    pub fn sign_state(
        &self,
        config: &RuntimeConfig,
        provider: &str,
        frontend_redirect: &str,
    ) -> AppResult<String> {
        sign_json(
            config.session_secret.as_bytes(),
            &OAuthState {
                provider: provider.to_owned(),
                frontend_redirect: frontend_redirect.to_owned(),
                exp: (Utc::now() + Duration::minutes(10)).timestamp(),
                nonce: Uuid::new_v4().to_string(),
            },
        )
    }

    pub fn verify_state(&self, config: &RuntimeConfig, token: &str) -> AppResult<OAuthState> {
        let payload: OAuthState = verify_json(config.session_secret.as_bytes(), token)?;
        if payload.exp < Utc::now().timestamp() {
            return Err(AppError::Validation("oauth state expired"));
        }
        Ok(payload)
    }

    pub async fn provision_google_identity(
        &self,
        profile: GoogleProfile,
    ) -> AppResult<(User, Organization, OAuthIdentity)> {
        let user = self
            .repo
            .upsert_user_by_email(
                &profile.email,
                &profile.name,
                profile.picture.as_deref(),
                "zh-TW",
            )
            .await?;

        let membership = self.repo.find_default_membership(user.id).await?;
        let organization = if let Some(membership) = membership {
            self.repo
                .list_user_organizations(user.id)
                .await?
                .into_iter()
                .find(|org| org.id == membership.organization_id)
                .ok_or(AppError::NotFound("organization"))?
        } else {
            let slug = format!("org-{}", &user.id.simple().to_string()[..8]);
            let organization = self
                .repo
                .create_organization(&slug, &format!("{} Workspace", user.display_name), "zh-TW")
                .await?;
            self.repo
                .create_membership(organization.id, user.id, "owner", true)
                .await?;
            organization
        };

        let identity = self
            .repo
            .upsert_oauth_identity(user.id, "google", &profile.sub, Some(&profile.email))
            .await?;

        Ok((user, organization, identity))
    }

    pub async fn create_signed_session(
        &self,
        config: &RuntimeConfig,
        user: &User,
        organization: &Organization,
        user_agent: Option<&str>,
    ) -> AppResult<SignedSession> {
        let session_id = Uuid::new_v4();
        let expires_at = Utc::now() + Duration::hours(config.session_ttl_hours);
        let token = sign_json(
            config.session_secret.as_bytes(),
            &SessionTokenPayload {
                sid: session_id,
                uid: user.id,
                oid: Some(organization.id),
                exp: expires_at.timestamp(),
            },
        )?;
        let token_hash = hash_token(&token);
        let session = self
            .repo
            .create_session(
                user.id,
                Some(organization.id),
                &token_hash,
                &session_id.to_string(),
                user_agent,
                expires_at,
            )
            .await?;

        Ok(SignedSession {
            token,
            session,
            expires_at,
        })
    }

    pub async fn get_auth_context_from_token(
        &self,
        config: &RuntimeConfig,
        token: &str,
    ) -> AppResult<Option<AuthContextDto>> {
        let payload: SessionTokenPayload = verify_json(config.session_secret.as_bytes(), token)?;
        if payload.exp < Utc::now().timestamp() {
            return Ok(None);
        }

        let token_hash = hash_token(token);
        let Some(session) = self.repo.find_session_by_hash(&token_hash).await? else {
            return Ok(None);
        };
        let Some(user) = self.repo.find_user_by_id(session.user_id).await? else {
            return Ok(None);
        };

        Ok(Some(AuthContextDto {
            user_id: user.id,
            organization_id: session.organization_id,
            display_name: user.display_name,
            email: user.email,
            locale: user.preferred_locale,
        }))
    }

    pub async fn switch_organization(
        &self,
        config: &RuntimeConfig,
        token: &str,
        organization_id: Uuid,
    ) -> AppResult<SignedSession> {
        let payload: SessionTokenPayload = verify_json(config.session_secret.as_bytes(), token)?;
        let token_hash = hash_token(token);
        let Some(existing_session) = self.repo.find_session_by_hash(&token_hash).await? else {
            return Err(AppError::NotFound("session"));
        };
        let membership = self
            .repo
            .find_membership_by_user_and_organization(payload.uid, organization_id)
            .await?;
        if membership.is_none() {
            return Err(AppError::Validation(
                "user is not a member of the target organization",
            ));
        }

        let updated_session = self
            .repo
            .update_session_organization(existing_session.id, organization_id)
            .await?;

        let expires_at = Utc::now() + Duration::hours(config.session_ttl_hours);
        let new_token = sign_json(
            config.session_secret.as_bytes(),
            &SessionTokenPayload {
                sid: updated_session.id,
                uid: payload.uid,
                oid: Some(organization_id),
                exp: expires_at.timestamp(),
            },
        )?;

        Ok(SignedSession {
            token: new_token,
            session: updated_session,
            expires_at,
        })
    }

    pub async fn logout(&self, token: &str) -> AppResult<()> {
        let token_hash = hash_token(token);
        self.repo.revoke_session_by_hash(&token_hash).await
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct OAuthProviderDescriptor {
    pub provider: String,
    pub display_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthState {
    pub provider: String,
    pub frontend_redirect: String,
    pub exp: i64,
    pub nonce: String,
}

#[derive(Debug, Clone)]
pub struct GoogleProfile {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub picture: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionTokenPayload {
    sid: Uuid,
    uid: Uuid,
    oid: Option<Uuid>,
    exp: i64,
}

#[derive(Debug, Clone)]
pub struct SignedSession {
    pub token: String,
    pub session: UserSession,
    pub expires_at: DateTime<Utc>,
}

fn sign_json<T: Serialize>(secret: &[u8], payload: &T) -> AppResult<String> {
    let json =
        serde_json::to_vec(payload).map_err(|err| AppError::Infrastructure(err.to_string()))?;
    let payload_encoded = URL_SAFE_NO_PAD.encode(json);
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;
    mac.update(payload_encoded.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{payload_encoded}.{signature}"))
}

fn verify_json<T: for<'de> Deserialize<'de>>(secret: &[u8], token: &str) -> AppResult<T> {
    let Some((payload_encoded, signature)) = token.split_once('.') else {
        return Err(AppError::Validation("invalid signed token format"));
    };
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;
    mac.update(payload_encoded.as_bytes());
    let expected = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    if expected != signature {
        return Err(AppError::Validation("invalid signed token signature"));
    }
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_encoded)
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;
    serde_json::from_slice(&payload_bytes).map_err(|err| AppError::Infrastructure(err.to_string()))
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}
