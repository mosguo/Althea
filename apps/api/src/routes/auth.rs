use althea_core::{config::RuntimeConfig, dto::OAuthBeginInput, error::AppError};
use althea_services::identity::{GoogleProfile, IdentityService};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{LOCATION, SET_COOKIE},
    },
    response::IntoResponse,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/providers", get(list_providers))
        .route("/context", get(auth_context))
        .route("/switch-organization", post(switch_organization))
        .route("/logout", post(logout))
        .route("/oauth/begin", post(begin_oauth))
        .route("/oauth/callback", post(callback_via_body))
        .route("/oauth/callback/{provider}", get(callback_via_query))
}

async fn list_providers(State(state): State<AppState>) -> impl IntoResponse {
    let service = IdentityService::new(state.db.clone());
    Json(service.list_oauth_providers(&state.config))
}

#[derive(Debug, Serialize)]
struct BeginOAuthResponse {
    authorization_url: String,
}

#[derive(Debug, Deserialize)]
struct SwitchOrganizationInput {
    organization_id: String,
}

async fn begin_oauth(
    State(state): State<AppState>,
    Json(input): Json<OAuthBeginInput>,
) -> Result<Json<BeginOAuthResponse>, AuthRouteError> {
    let service = IdentityService::new(state.db.clone());
    match input.provider.as_str() {
        "google" => {
            let url =
                service.build_google_authorization_url(&state.config, Some(&input.redirect_uri))?;
            Ok(Json(BeginOAuthResponse {
                authorization_url: url,
            }))
        }
        _ => Err(AuthRouteError::new(
            StatusCode::BAD_REQUEST,
            "provider is not supported",
        )),
    }
}

async fn auth_context(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AuthRouteError> {
    let service = IdentityService::new(state.db.clone());
    let token = extract_session_token(&state.config, &headers)
        .ok_or_else(|| AuthRouteError::new(StatusCode::UNAUTHORIZED, "missing session token"))?;

    let Some(context) = service
        .get_auth_context_from_token(&state.config, &token)
        .await?
    else {
        return Err(AuthRouteError::new(
            StatusCode::UNAUTHORIZED,
            "session is not valid",
        ));
    };

    Ok(Json(context))
}

async fn switch_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<SwitchOrganizationInput>,
) -> Result<impl IntoResponse, AuthRouteError> {
    let service = IdentityService::new(state.db.clone());
    let token = extract_session_token(&state.config, &headers)
        .ok_or_else(|| AuthRouteError::new(StatusCode::UNAUTHORIZED, "missing session token"))?;
    let organization_id = Uuid::parse_str(&input.organization_id)
        .map_err(|_| AuthRouteError::new(StatusCode::BAD_REQUEST, "invalid organization id"))?;
    let session = service
        .switch_organization(&state.config, &token, organization_id)
        .await?;
    let cookie = build_session_cookie(&state.config, &session.token, session.expires_at)?;
    let mut response_headers = HeaderMap::new();
    response_headers.insert(SET_COOKIE, cookie);
    Ok((
        StatusCode::OK,
        response_headers,
        Json(serde_json::json!({
            "session_token": session.token,
            "organization_id": session.session.organization_id,
            "expires_at": session.expires_at,
        })),
    ))
}

async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AuthRouteError> {
    let service = IdentityService::new(state.db.clone());
    let token = extract_session_token(&state.config, &headers)
        .ok_or_else(|| AuthRouteError::new(StatusCode::UNAUTHORIZED, "missing session token"))?;
    service.logout(&token).await?;

    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&format!(
            "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
            state.config.session_cookie_name
        ))
        .map_err(|_| {
            AuthRouteError::new(StatusCode::INTERNAL_SERVER_ERROR, "failed to clear cookie")
        })?,
    );
    Ok((StatusCode::NO_CONTENT, response_headers))
}

#[derive(Debug, Deserialize)]
struct OAuthCallbackQuery {
    code: String,
    state: String,
}

#[derive(Debug, Deserialize)]
struct OAuthCallbackBody {
    provider: String,
    code: String,
    state: String,
}

#[derive(Debug, Serialize)]
struct OAuthCallbackResponse {
    session_token: String,
    expires_at: DateTime<Utc>,
    frontend_redirect: String,
}

async fn callback_via_query(
    State(state): State<AppState>,
    axum::extract::Path(provider): axum::extract::Path<String>,
    Query(query): Query<OAuthCallbackQuery>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AuthRouteError> {
    complete_oauth_callback(state, provider, query.code, query.state, headers, true).await
}

async fn callback_via_body(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<OAuthCallbackBody>,
) -> Result<impl IntoResponse, AuthRouteError> {
    complete_oauth_callback(state, body.provider, body.code, body.state, headers, false).await
}

async fn complete_oauth_callback(
    state: AppState,
    provider: String,
    code: String,
    state_token: String,
    headers: HeaderMap,
    redirect_to_frontend: bool,
) -> Result<impl IntoResponse, AuthRouteError> {
    if provider != "google" {
        return Err(AuthRouteError::new(
            StatusCode::BAD_REQUEST,
            "provider is not supported",
        ));
    }

    let service = IdentityService::new(state.db.clone());
    let signed_state = service.verify_state(&state.config, &state_token)?;
    let google_user = exchange_google_code(&state, &code).await?;
    let (user, organization, _identity) = service.provision_google_identity(google_user).await?;
    let user_agent = headers
        .get("user-agent")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let session = service
        .create_signed_session(&state.config, &user, &organization, user_agent.as_deref())
        .await?;

    let cookie = build_session_cookie(&state.config, &session.token, session.expires_at)?;

    if redirect_to_frontend {
        let location = format!(
            "{}?session_token={}",
            signed_state.frontend_redirect, session.token
        );
        let mut response_headers = HeaderMap::new();
        response_headers.insert(
            LOCATION,
            HeaderValue::from_str(&location).map_err(|_| {
                AuthRouteError::new(StatusCode::INTERNAL_SERVER_ERROR, "invalid redirect url")
            })?,
        );
        response_headers.insert(SET_COOKIE, cookie);
        return Ok((StatusCode::FOUND, response_headers).into_response());
    }

    let mut response_headers = HeaderMap::new();
    response_headers.insert(SET_COOKIE, cookie);
    Ok((
        StatusCode::OK,
        response_headers,
        Json(OAuthCallbackResponse {
            session_token: session.token,
            expires_at: session.expires_at,
            frontend_redirect: signed_state.frontend_redirect,
        }),
    )
        .into_response())
}

#[derive(Debug, Deserialize)]
struct GoogleTokenResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct GoogleUserInfoResponse {
    sub: String,
    email: String,
    name: String,
    picture: Option<String>,
}

async fn exchange_google_code(
    state: &AppState,
    code: &str,
) -> Result<GoogleProfile, AuthRouteError> {
    let client_id = state.config.google_client_id.as_deref().ok_or_else(|| {
        AuthRouteError::new(StatusCode::BAD_REQUEST, "google oauth is not configured")
    })?;
    let client_secret = state
        .config
        .google_client_secret
        .as_deref()
        .ok_or_else(|| {
            AuthRouteError::new(StatusCode::BAD_REQUEST, "google oauth is not configured")
        })?;
    let redirect_uri = state.config.google_redirect_uri.as_deref().ok_or_else(|| {
        AuthRouteError::new(
            StatusCode::BAD_REQUEST,
            "google redirect uri is not configured",
        )
    })?;

    let token = state
        .http_client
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
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?
        .error_for_status()
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?
        .json::<GoogleTokenResponse>()
        .await
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?;

    let profile = state
        .http_client
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(token.access_token)
        .send()
        .await
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?
        .error_for_status()
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?
        .json::<GoogleUserInfoResponse>()
        .await
        .map_err(|err| AuthRouteError::new(StatusCode::BAD_GATEWAY, &err.to_string()))?;

    Ok(GoogleProfile {
        sub: profile.sub,
        email: profile.email,
        name: profile.name,
        picture: profile.picture,
    })
}

fn build_session_cookie(
    config: &RuntimeConfig,
    token: &str,
    expires_at: DateTime<Utc>,
) -> Result<HeaderValue, AuthRouteError> {
    let cookie = format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Expires={}",
        config.session_cookie_name,
        token,
        expires_at.format("%a, %d %b %Y %H:%M:%S GMT")
    );
    HeaderValue::from_str(&cookie).map_err(|_| {
        AuthRouteError::new(StatusCode::INTERNAL_SERVER_ERROR, "failed to build cookie")
    })
}

pub(crate) fn extract_session_token(config: &RuntimeConfig, headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-session-token")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("cookie")
                .and_then(|value| value.to_str().ok())
                .and_then(|cookie_header| {
                    cookie_header.split(';').find_map(|pair| {
                        let trimmed = pair.trim();
                        let prefix = format!("{}=", config.session_cookie_name);
                        trimmed.strip_prefix(&prefix).map(str::to_owned)
                    })
                })
        })
}

#[derive(Debug)]
struct AuthRouteError {
    status: StatusCode,
    message: String,
}

impl AuthRouteError {
    fn new(status: StatusCode, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }
}

impl From<AppError> for AuthRouteError {
    fn from(value: AppError) -> Self {
        Self::new(StatusCode::BAD_REQUEST, &value.to_string())
    }
}

impl IntoResponse for AuthRouteError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}
