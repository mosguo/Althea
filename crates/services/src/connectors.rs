use althea_core::{
    config::RuntimeConfig,
    error::{AppError, AppResult},
    model::{
        AuditLog, BriefingSnapshot, ConnectorAccount, ConnectorSyncState, ConnectorTokenRef, Job,
        NotificationMessage, TaskSnapshot,
    },
};
use althea_db::repositories::connectors::{ConnectorAccountWithSyncState, ConnectorRepository};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Sha256;
use sqlx::PgPool;
use url::Url;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct ConnectorService {
    repo: ConnectorRepository,
}

impl ConnectorService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: ConnectorRepository::new(pool),
        }
    }

    pub fn list_providers(&self, config: &RuntimeConfig) -> Vec<ConnectorProviderDescriptor> {
        vec![
            ConnectorProviderDescriptor {
                provider: "gmail".to_owned(),
                display_name: "Gmail".to_owned(),
                enabled: config.google_client_id.is_some()
                    && config.google_client_secret.is_some()
                    && config.google_connector_redirect_uri.is_some(),
            },
            ConnectorProviderDescriptor {
                provider: "outlook".to_owned(),
                display_name: "Outlook".to_owned(),
                enabled: config.microsoft_client_id.is_some()
                    && config.microsoft_client_secret.is_some()
                    && config.microsoft_redirect_uri.is_some(),
            },
        ]
    }

    pub async fn list_accounts(&self, user_id: Uuid) -> AppResult<Vec<ConnectorAccountDto>> {
        let accounts = self.repo.list_accounts_for_user(user_id).await?;
        Ok(accounts.into_iter().map(Into::into).collect())
    }

    pub fn build_authorization_url(
        &self,
        config: &RuntimeConfig,
        provider: &str,
        user_id: Uuid,
        organization_id: Option<Uuid>,
        frontend_redirect: &str,
    ) -> AppResult<String> {
        let state = sign_json(
            config.session_secret.as_bytes(),
            &ConnectorOAuthState {
                provider: provider.to_owned(),
                user_id,
                organization_id,
                frontend_redirect: frontend_redirect.to_owned(),
                exp: (Utc::now() + Duration::minutes(10)).timestamp(),
                nonce: Uuid::new_v4().to_string(),
            },
        )?;

        match provider {
            "gmail" => self.build_google_authorization_url(config, &state),
            "outlook" => self.build_microsoft_authorization_url(config, &state),
            _ => Err(AppError::Validation("connector provider is not supported")),
        }
    }

    pub async fn complete_callback(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        provider: &str,
        code: &str,
        state_token: &str,
    ) -> AppResult<ConnectorAuthorizationResult> {
        let state: ConnectorOAuthState =
            verify_json(config.session_secret.as_bytes(), state_token)?;
        if state.exp < Utc::now().timestamp() {
            return Err(AppError::Validation("connector oauth state expired"));
        }
        if state.provider != provider {
            return Err(AppError::Validation("connector oauth provider mismatch"));
        }

        let authorization = match provider {
            "gmail" => {
                self.authorize_gmail(config, http_client, code, &state)
                    .await?
            }
            "outlook" => {
                self.authorize_outlook(config, http_client, code, &state)
                    .await?
            }
            _ => return Err(AppError::Validation("connector provider is not supported")),
        };

        let account = if let Some(existing) = self
            .repo
            .find_account_by_provider_account(
                state.user_id,
                provider,
                &authorization.provider_account_id,
            )
            .await?
        {
            self.repo
                .update_account_authorization(
                    existing.id,
                    state.organization_id,
                    &authorization.provider_account_id,
                    &authorization.label,
                )
                .await?
        } else {
            self.repo
                .create_account(
                    state.user_id,
                    state.organization_id,
                    provider,
                    &authorization.provider_account_id,
                    &authorization.label,
                )
                .await?
        };

        self.repo
            .upsert_token_ref(
                account.id,
                authorization.access_token.as_deref(),
                authorization.refresh_token.as_deref(),
                authorization.token_expires_at,
                &authorization.scopes,
            )
            .await?;
        let sync_state = self
            .repo
            .upsert_sync_state(account.id, "idle", None)
            .await?;

        Ok(ConnectorAuthorizationResult {
            account: ConnectorAccountDto {
                id: account.id,
                provider: account.provider,
                label: account.label,
                status: account.status,
                provider_account_id: account.provider_account_id,
                last_authorized_at: account.last_authorized_at,
                revoked_at: account.revoked_at,
                sync_state: Some(ConnectorSyncStateDto::from(sync_state)),
            },
            frontend_redirect: state.frontend_redirect,
        })
    }

    pub async fn revoke_account(
        &self,
        account_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<ConnectorAccountDto> {
        let Some(account) = self.repo.find_account_for_user(account_id, user_id).await? else {
            return Err(AppError::NotFound("connector account"));
        };
        let account = self.repo.revoke_account(account.id).await?;
        self.repo.clear_token_ref(account.id).await?;
        let sync_state = self
            .repo
            .upsert_sync_state(account.id, "revoked", Some("connector revoked by user"))
            .await?;

        Ok(ConnectorAccountDto {
            id: account.id,
            provider: account.provider,
            label: account.label,
            status: account.status,
            provider_account_id: account.provider_account_id,
            last_authorized_at: account.last_authorized_at,
            revoked_at: account.revoked_at,
            sync_state: Some(ConnectorSyncStateDto::from(sync_state)),
        })
    }

    pub async fn sync_account(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        account_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<ConnectorSyncResult> {
        let Some(account) = self.repo.find_account_for_user(account_id, user_id).await? else {
            return Err(AppError::NotFound("connector account"));
        };
        if account.status != "active" {
            return Err(AppError::Validation("connector account is not active"));
        }

        let Some(token_ref) = self.repo.find_token_ref(account.id).await? else {
            return Err(AppError::Validation("connector token is not available"));
        };
        if token_ref.access_token_ref.is_none() && token_ref.refresh_token_ref.is_none() {
            return Err(AppError::Validation("connector token is not available"));
        }

        self.repo.mark_sync_started(account.id).await?;

        let sync_payload = self
            .build_sync_payload(config, http_client, &account, &token_ref)
            .await?;
        let snapshot_date = Utc::now().date_naive();
        let task_snapshot = self
            .repo
            .upsert_task_snapshot(
                account.user_id,
                account.organization_id,
                account.id,
                snapshot_date,
                sync_payload.task_payload,
            )
            .await?;
        let briefing_snapshot = self
            .repo
            .upsert_briefing_snapshot(
                account.user_id,
                account.organization_id,
                account.id,
                snapshot_date,
                sync_payload.briefing_payload,
            )
            .await?;
        let sync_state = self
            .repo
            .mark_sync_completed(
                account.id,
                "success",
                Some(&format!("{}-{}", account.provider, snapshot_date)),
                None,
            )
            .await?;
        let notification = self
            .repo
            .create_notification(
                account.user_id,
                account.organization_id,
                account.id,
                task_snapshot.id,
                briefing_snapshot.id,
                &format!("{} sync complete", account.provider.to_uppercase()),
                &sync_payload.notification_body,
                "briefing",
            )
            .await?;
        let job = self
            .repo
            .create_job(
                account.organization_id,
                account.user_id,
                account.id,
                task_snapshot.id,
                briefing_snapshot.id,
                notification.id,
                "connector_sync",
                "completed",
                serde_json::json!({
                    "provider": account.provider,
                    "label": account.label,
                    "snapshot_date": snapshot_date,
                    "source": sync_payload.source,
                    "unread_count": sync_payload.unread_count,
                }),
            )
            .await?;
        let audit_log = self
            .repo
            .create_audit_log(
                account.organization_id,
                Some(account.user_id),
                "connector.sync.completed",
                "connector_account",
                Some(account.id),
                serde_json::json!({
                    "provider": account.provider,
                    "label": account.label,
                    "task_snapshot_id": task_snapshot.id,
                    "briefing_snapshot_id": briefing_snapshot.id,
                    "notification_message_id": notification.id,
                    "job_id": job.id,
                    "source": sync_payload.source,
                    "unread_count": sync_payload.unread_count,
                }),
            )
            .await?;

        Ok(ConnectorSyncResult {
            account: ConnectorAccountDto {
                id: account.id,
                provider: account.provider,
                label: account.label,
                status: account.status,
                provider_account_id: account.provider_account_id,
                last_authorized_at: account.last_authorized_at,
                revoked_at: account.revoked_at,
                sync_state: Some(sync_state.into()),
            },
            task_snapshot: TaskSnapshotDto::from(task_snapshot),
            briefing_snapshot: BriefingSnapshotDto::from(briefing_snapshot),
            notification: NotificationMessageDto::from(notification),
            job: JobDto::from(job),
            audit_log: AuditLogDto::from(audit_log),
        })
    }

    pub async fn latest_task_snapshot(&self, user_id: Uuid) -> AppResult<Option<TaskSnapshotDto>> {
        Ok(self
            .repo
            .find_latest_task_snapshot(user_id)
            .await?
            .map(Into::into))
    }

    pub async fn latest_briefing_snapshot(
        &self,
        user_id: Uuid,
    ) -> AppResult<Option<BriefingSnapshotDto>> {
        Ok(self
            .repo
            .find_latest_briefing_snapshot(user_id)
            .await?
            .map(Into::into))
    }

    pub async fn list_notifications(
        &self,
        user_id: Uuid,
    ) -> AppResult<Vec<NotificationMessageDto>> {
        Ok(self
            .repo
            .list_notifications_for_user(user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    fn build_google_authorization_url(
        &self,
        config: &RuntimeConfig,
        state: &str,
    ) -> AppResult<String> {
        let client_id = config
            .google_client_id
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;
        let redirect_uri = config
            .google_connector_redirect_uri
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;

        let mut url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth")
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair(
                "scope",
                "openid email profile https://www.googleapis.com/auth/gmail.readonly",
            )
            .append_pair("access_type", "offline")
            .append_pair("prompt", "consent")
            .append_pair("state", state);
        Ok(url.to_string())
    }

    fn build_microsoft_authorization_url(
        &self,
        config: &RuntimeConfig,
        state: &str,
    ) -> AppResult<String> {
        let client_id = config
            .microsoft_client_id
            .as_deref()
            .ok_or(AppError::Validation(
                "microsoft connector is not configured",
            ))?;
        let redirect_uri = config
            .microsoft_redirect_uri
            .as_deref()
            .ok_or(AppError::Validation(
                "microsoft connector is not configured",
            ))?;

        let mut url = Url::parse("https://login.microsoftonline.com/common/oauth2/v2.0/authorize")
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("response_mode", "query")
            .append_pair(
                "scope",
                "offline_access openid profile email User.Read Mail.Read",
            )
            .append_pair("state", state);
        Ok(url.to_string())
    }

    async fn authorize_gmail(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        code: &str,
        _state: &ConnectorOAuthState,
    ) -> AppResult<AuthorizedConnectorProfile> {
        let client_id = config
            .google_client_id
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;
        let client_secret = config
            .google_client_secret
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;
        let redirect_uri = config
            .google_connector_redirect_uri
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;

        let token = http_client
            .post("https://oauth2.googleapis.com/token")
            .form(&[
                ("code", code),
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("redirect_uri", redirect_uri),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<GoogleTokenResponse>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        let profile = http_client
            .get("https://openidconnect.googleapis.com/v1/userinfo")
            .bearer_auth(&token.access_token)
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<GoogleConnectorProfile>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(AuthorizedConnectorProfile {
            provider_account_id: profile.sub,
            label: profile.email.clone(),
            access_token: Some(token.access_token),
            refresh_token: token.refresh_token,
            token_expires_at: token
                .expires_in
                .map(|seconds| Utc::now() + Duration::seconds(seconds)),
            scopes: token.scope.map(parse_scope_list).unwrap_or_else(|| {
                vec![
                    "openid".to_owned(),
                    "email".to_owned(),
                    "profile".to_owned(),
                    "https://www.googleapis.com/auth/gmail.readonly".to_owned(),
                ]
            }),
        })
    }

    async fn authorize_outlook(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        code: &str,
        _state: &ConnectorOAuthState,
    ) -> AppResult<AuthorizedConnectorProfile> {
        let client_id = config
            .microsoft_client_id
            .as_deref()
            .ok_or(AppError::Validation(
                "microsoft connector is not configured",
            ))?;
        let client_secret =
            config
                .microsoft_client_secret
                .as_deref()
                .ok_or(AppError::Validation(
                    "microsoft connector is not configured",
                ))?;
        let redirect_uri = config
            .microsoft_redirect_uri
            .as_deref()
            .ok_or(AppError::Validation(
                "microsoft connector is not configured",
            ))?;

        let token = http_client
            .post("https://login.microsoftonline.com/common/oauth2/v2.0/token")
            .form(&[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("code", code),
                ("redirect_uri", redirect_uri),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<MicrosoftTokenResponse>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        let profile = http_client
            .get("https://graph.microsoft.com/v1.0/me")
            .bearer_auth(&token.access_token)
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<MicrosoftConnectorProfile>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        Ok(AuthorizedConnectorProfile {
            provider_account_id: profile.id,
            label: profile
                .mail
                .or(profile.user_principal_name)
                .unwrap_or_else(|| "Outlook account".to_owned()),
            access_token: Some(token.access_token),
            refresh_token: token.refresh_token,
            token_expires_at: token
                .expires_in
                .map(|seconds| Utc::now() + Duration::seconds(seconds)),
            scopes: token.scope.map(parse_scope_list).unwrap_or_else(|| {
                vec![
                    "offline_access".to_owned(),
                    "openid".to_owned(),
                    "profile".to_owned(),
                    "email".to_owned(),
                    "User.Read".to_owned(),
                    "Mail.Read".to_owned(),
                ]
            }),
        })
    }

    async fn build_sync_payload(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        account: &ConnectorAccount,
        token_ref: &ConnectorTokenRef,
    ) -> AppResult<GeneratedSyncPayload> {
        match account.provider.as_str() {
            "gmail" => {
                self.build_gmail_sync_payload(config, http_client, account, token_ref)
                    .await
            }
            _ => Ok(build_demo_sync_payload(&account.provider, &account.label)),
        }
    }

    async fn build_gmail_sync_payload(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        account: &ConnectorAccount,
        token_ref: &ConnectorTokenRef,
    ) -> AppResult<GeneratedSyncPayload> {
        let access_token = self
            .ensure_google_access_token(config, http_client, account.id, token_ref)
            .await?;
        let unread_messages = fetch_gmail_unread_messages(http_client, &access_token, 10).await?;
        let analysis = analyze_gmail_messages(config, http_client, &account.label, &unread_messages)
            .await
            .unwrap_or_else(|_| heuristic_todo_summary(&account.label, &unread_messages));

        Ok(GeneratedSyncPayload {
            source: "gmail_unread_live".to_owned(),
            unread_count: unread_messages.len(),
            notification_body: analysis.summary.clone(),
            task_payload: json!({
                "provider": account.provider,
                "label": account.label,
                "source": "gmail_unread_live",
                "unread_count": unread_messages.len(),
                "tasks": analysis.tasks,
                "messages": unread_messages,
            }),
            briefing_payload: json!({
                "provider": account.provider,
                "label": account.label,
                "source": "gmail_unread_live",
                "unread_count": unread_messages.len(),
                "briefing": analysis.summary,
                "messages": unread_messages,
                "today_todos": analysis.tasks,
            }),
        })
    }

    async fn ensure_google_access_token(
        &self,
        config: &RuntimeConfig,
        http_client: &Client,
        connector_account_id: Uuid,
        token_ref: &ConnectorTokenRef,
    ) -> AppResult<String> {
        let is_expired = token_ref
            .token_expires_at
            .map(|value| value <= Utc::now() + Duration::minutes(2))
            .unwrap_or(false);

        if let Some(access_token) = token_ref.access_token_ref.clone().filter(|_| !is_expired) {
            return Ok(access_token);
        }

        let refresh_token = token_ref
            .refresh_token_ref
            .as_deref()
            .ok_or(AppError::Validation("gmail refresh token is not available"))?;
        let client_id = config
            .google_client_id
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;
        let client_secret = config
            .google_client_secret
            .as_deref()
            .ok_or(AppError::Validation("google connector is not configured"))?;

        let token = http_client
            .post("https://oauth2.googleapis.com/token")
            .form(&[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("refresh_token", refresh_token),
                ("grant_type", "refresh_token"),
            ])
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<GoogleRefreshTokenResponse>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;

        self.repo
            .upsert_token_ref(
                connector_account_id,
                Some(&token.access_token),
                Some(refresh_token),
                token.expires_in.map(|seconds| Utc::now() + Duration::seconds(seconds)),
                &token_ref.scopes,
            )
            .await?;

        Ok(token.access_token)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectorProviderDescriptor {
    pub provider: String,
    pub display_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectorAccountDto {
    pub id: Uuid,
    pub provider: String,
    pub label: String,
    pub status: String,
    pub provider_account_id: Option<String>,
    pub last_authorized_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub sync_state: Option<ConnectorSyncStateDto>,
}

impl From<ConnectorAccountWithSyncState> for ConnectorAccountDto {
    fn from(value: ConnectorAccountWithSyncState) -> Self {
        Self {
            id: value.account.id,
            provider: value.account.provider,
            label: value.account.label,
            status: value.account.status,
            provider_account_id: value.account.provider_account_id,
            last_authorized_at: value.account.last_authorized_at,
            revoked_at: value.account.revoked_at,
            sync_state: value.sync_state.map(Into::into),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectorSyncStateDto {
    pub last_sync_status: String,
    pub last_sync_started_at: Option<DateTime<Utc>>,
    pub last_sync_finished_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl From<ConnectorSyncState> for ConnectorSyncStateDto {
    fn from(value: ConnectorSyncState) -> Self {
        Self {
            last_sync_status: value.last_sync_status,
            last_sync_started_at: value.last_sync_started_at,
            last_sync_finished_at: value.last_sync_finished_at,
            last_error: value.last_error,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ConnectorOAuthState {
    provider: String,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    frontend_redirect: String,
    exp: i64,
    nonce: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectorAuthorizationResult {
    pub account: ConnectorAccountDto,
    pub frontend_redirect: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectorSyncResult {
    pub account: ConnectorAccountDto,
    pub task_snapshot: TaskSnapshotDto,
    pub briefing_snapshot: BriefingSnapshotDto,
    pub notification: NotificationMessageDto,
    pub job: JobDto,
    pub audit_log: AuditLogDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskSnapshotDto {
    pub id: Uuid,
    pub snapshot_date: chrono::NaiveDate,
    pub payload: serde_json::Value,
    pub generated_at: DateTime<Utc>,
}

impl From<TaskSnapshot> for TaskSnapshotDto {
    fn from(value: TaskSnapshot) -> Self {
        Self {
            id: value.id,
            snapshot_date: value.snapshot_date,
            payload: value.payload,
            generated_at: value.generated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BriefingSnapshotDto {
    pub id: Uuid,
    pub snapshot_date: chrono::NaiveDate,
    pub payload: serde_json::Value,
    pub generated_at: DateTime<Utc>,
}

impl From<BriefingSnapshot> for BriefingSnapshotDto {
    fn from(value: BriefingSnapshot) -> Self {
        Self {
            id: value.id,
            snapshot_date: value.snapshot_date,
            payload: value.payload,
            generated_at: value.generated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NotificationMessageDto {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub category: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<NotificationMessage> for NotificationMessageDto {
    fn from(value: NotificationMessage) -> Self {
        Self {
            id: value.id,
            title: value.title,
            body: value.body,
            category: value.category,
            status: value.status,
            created_at: value.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct JobDto {
    pub id: Uuid,
    pub job_type: String,
    pub status: String,
    pub queue_name: String,
    pub queued_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl From<Job> for JobDto {
    fn from(value: Job) -> Self {
        Self {
            id: value.id,
            job_type: value.job_type,
            status: value.status,
            queue_name: value.queue_name,
            queued_at: value.queued_at,
            finished_at: value.finished_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditLogDto {
    pub id: Uuid,
    pub action: String,
    pub subject_type: String,
    pub created_at: DateTime<Utc>,
    pub metadata: serde_json::Value,
}

impl From<AuditLog> for AuditLogDto {
    fn from(value: AuditLog) -> Self {
        Self {
            id: value.id,
            action: value.action,
            subject_type: value.subject_type,
            created_at: value.created_at,
            metadata: value.metadata,
        }
    }
}

#[derive(Debug, Deserialize)]
struct GoogleTokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    scope: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleRefreshTokenResponse {
    access_token: String,
    expires_in: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct GoogleConnectorProfile {
    sub: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct MicrosoftTokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    scope: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MicrosoftConnectorProfile {
    id: String,
    mail: Option<String>,
    user_principal_name: Option<String>,
}

struct AuthorizedConnectorProfile {
    provider_account_id: String,
    label: String,
    access_token: Option<String>,
    refresh_token: Option<String>,
    token_expires_at: Option<DateTime<Utc>>,
    scopes: Vec<String>,
}

struct GeneratedSyncPayload {
    source: String,
    unread_count: usize,
    notification_body: String,
    task_payload: serde_json::Value,
    briefing_payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GmailMessageSummary {
    id: String,
    thread_id: String,
    subject: String,
    from: String,
    snippet: String,
    received_at: Option<String>,
    unread: bool,
}

#[derive(Debug, Deserialize)]
struct GmailMessageListResponse {
    messages: Option<Vec<GmailMessageListItem>>,
}

#[derive(Debug, Deserialize)]
struct GmailMessageListItem {
    id: String,
}

#[derive(Debug, Deserialize)]
struct GmailMessageDetailResponse {
    id: String,
    thread_id: String,
    label_ids: Option<Vec<String>>,
    snippet: Option<String>,
    payload: Option<GmailPayload>,
}

impl GmailMessageDetailResponse {
    fn header(&self, name: &str) -> Option<String> {
        self.payload
            .as_ref()?
            .headers
            .as_ref()?
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .map(|header| header.value.clone())
    }
}

#[derive(Debug, Deserialize)]
struct GmailPayload {
    headers: Option<Vec<GmailHeader>>,
}

#[derive(Debug, Deserialize)]
struct GmailHeader {
    name: String,
    value: String,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatCompletionResponse {
    choices: Vec<OpenAiChatChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatChoice {
    message: OpenAiChatMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatMessage {
    content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TodoAnalysis {
    summary: String,
    tasks: Vec<serde_json::Value>,
}

fn build_demo_sync_payload(provider: &str, label: &str) -> GeneratedSyncPayload {
    let tasks = match provider {
        "gmail" => vec![
            serde_json::json!({ "title": format!("Review unread messages from {}", label), "priority": "high" }),
            serde_json::json!({ "title": "Reply to finance team update", "priority": "medium" }),
            serde_json::json!({ "title": "Archive low-signal newsletters", "priority": "low" }),
        ],
        "outlook" => vec![
            serde_json::json!({ "title": format!("Triage Outlook follow-ups for {}", label), "priority": "high" }),
            serde_json::json!({ "title": "Prepare responses for pending approvals", "priority": "medium" }),
            serde_json::json!({ "title": "Flag calendar-linked mail for the next standup", "priority": "low" }),
        ],
        _ => vec![
            serde_json::json!({ "title": "Review synced connector activity", "priority": "medium" }),
        ],
    };

    let briefing = match provider {
        "gmail" => format!(
            "Gmail sync completed for {}. Three inbox actions were extracted and the highest priority item is reviewing unread executive messages.",
            label
        ),
        "outlook" => format!(
            "Outlook sync completed for {}. Follow-ups and approval-related mail were summarized for the next work block.",
            label
        ),
        _ => format!("Connector sync completed for {}.", label),
    };

    GeneratedSyncPayload {
        source: "demo_generated".to_owned(),
        unread_count: tasks.len(),
        notification_body: briefing.clone(),
        task_payload: serde_json::json!({
            "provider": provider,
            "label": label,
            "source": "demo_generated",
            "tasks": tasks,
        }),
        briefing_payload: serde_json::json!({
            "provider": provider,
            "label": label,
            "source": "demo_generated",
            "briefing": briefing,
        }),
    }
}

async fn fetch_gmail_unread_messages(
    http_client: &Client,
    access_token: &str,
    max_results: usize,
) -> AppResult<Vec<GmailMessageSummary>> {
    let list = http_client
        .get("https://gmail.googleapis.com/gmail/v1/users/me/messages")
        .bearer_auth(access_token)
        .query(&[
            ("q", "is:unread in:inbox"),
            ("maxResults", &max_results.to_string()),
        ])
        .send()
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?
        .error_for_status()
        .map_err(|err| AppError::Infrastructure(err.to_string()))?
        .json::<GmailMessageListResponse>()
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

    let mut messages = Vec::new();
    for message in list.messages.unwrap_or_default() {
        let detail = http_client
            .get(format!(
                "https://gmail.googleapis.com/gmail/v1/users/me/messages/{}",
                message.id
            ))
            .bearer_auth(access_token)
            .query(&[
                ("format", "metadata"),
                ("metadataHeaders", "Subject"),
                ("metadataHeaders", "From"),
                ("metadataHeaders", "Date"),
            ])
            .send()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .error_for_status()
            .map_err(|err| AppError::Infrastructure(err.to_string()))?
            .json::<GmailMessageDetailResponse>()
            .await
            .map_err(|err| AppError::Infrastructure(err.to_string()))?;
        let subject = detail
            .header("Subject")
            .unwrap_or_else(|| "(No subject)".to_owned());
        let from = detail
            .header("From")
            .unwrap_or_else(|| "Unknown sender".to_owned());
        let received_at = detail.header("Date");
        let unread = detail
            .label_ids
            .as_ref()
            .map(|labels| labels.iter().any(|label| label == "UNREAD"))
            .unwrap_or(false);

        messages.push(GmailMessageSummary {
            id: detail.id,
            thread_id: detail.thread_id,
            subject,
            from,
            snippet: detail.snippet.unwrap_or_default(),
            received_at,
            unread,
        });
    }

    Ok(messages)
}

async fn analyze_gmail_messages(
    config: &RuntimeConfig,
    http_client: &Client,
    label: &str,
    unread_messages: &[GmailMessageSummary],
) -> AppResult<TodoAnalysis> {
    let Some(api_key) = config.openai_api_key.as_deref() else {
        return Ok(heuristic_todo_summary(label, unread_messages));
    };
    let model = config.openai_model.as_deref().unwrap_or("gpt-4.1-mini");
    let message_json = serde_json::to_string(unread_messages)
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

    let response = http_client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&json!({
            "model": model,
            "response_format": { "type": "json_object" },
            "messages": [
                {
                    "role": "system",
                    "content": "You analyze unread Gmail messages and return JSON only. Required keys: summary:string, tasks:array. Each task must include title, priority, source_message_id."
                },
                {
                    "role": "user",
                    "content": format!(
                        "Mailbox label: {}\\nUnread Gmail messages: {}\\nInfer today's actionable todo summary from the unread inbox and return JSON only.",
                        label, message_json
                    )
                }
            ]
        }))
        .send()
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?
        .error_for_status()
        .map_err(|err| AppError::Infrastructure(err.to_string()))?
        .json::<OpenAiChatCompletionResponse>()
        .await
        .map_err(|err| AppError::Infrastructure(err.to_string()))?;

    let content = response
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .ok_or(AppError::Infrastructure(
            "openai response did not contain message content".to_owned(),
        ))?;

    serde_json::from_str::<TodoAnalysis>(&content)
        .map_err(|err| AppError::Infrastructure(err.to_string()))
}

fn heuristic_todo_summary(label: &str, unread_messages: &[GmailMessageSummary]) -> TodoAnalysis {
    if unread_messages.is_empty() {
        return TodoAnalysis {
            summary: format!(
                "Gmail sync completed for {}. There are no unread inbox messages that require action right now.",
                label
            ),
            tasks: vec![json!({
                "title": "No urgent unread email follow-up required",
                "priority": "low",
                "source_message_id": serde_json::Value::Null,
            })],
        };
    }

    TodoAnalysis {
        summary: format!(
            "Gmail sync completed for {}. {} unread inbox messages were reviewed and the most urgent next step is responding to action-oriented threads first.",
            label,
            unread_messages.len()
        ),
        tasks: unread_messages
            .iter()
            .take(5)
            .map(|message| {
                json!({
                    "title": format!("Review and respond: {}", message.subject),
                    "priority": infer_priority(message),
                    "source_message_id": message.id,
                })
            })
            .collect(),
    }
}

fn infer_priority(message: &GmailMessageSummary) -> &'static str {
    let haystack = format!("{} {}", message.subject, message.snippet).to_lowercase();
    if ["urgent", "asap", "today", "deadline", "approve"]
        .iter()
        .any(|needle| haystack.contains(needle))
    {
        "high"
    } else if ["follow up", "meeting", "review", "confirm"]
        .iter()
        .any(|needle| haystack.contains(needle))
    {
        "medium"
    } else {
        "low"
    }
}

fn parse_scope_list(value: String) -> Vec<String> {
    value
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>()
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
