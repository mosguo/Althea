use serde::Deserialize;

fn default_app_name() -> String {
    "Althea".to_owned()
}

fn default_app_env() -> String {
    "development".to_owned()
}

fn default_host() -> String {
    "0.0.0.0".to_owned()
}

fn default_port() -> u16 {
    8080
}

fn default_database_url() -> String {
    "postgres://postgres:postgres@127.0.0.1:5432/althea".to_owned()
}

fn default_max_db_connections() -> u32 {
    5
}

fn default_demo_mode() -> bool {
    false
}

fn default_frontend_url() -> String {
    "http://127.0.0.1:4174".to_owned()
}

fn default_session_cookie_name() -> String {
    "althea_session".to_owned()
}

fn default_session_secret() -> String {
    "change-me-in-production".to_owned()
}

fn default_session_ttl_hours() -> i64 {
    720
}

fn default_worker_concurrency() -> i32 {
    2
}

fn default_queue_rate_limit_per_minute() -> i32 {
    30
}

fn default_queue_poll_interval_ms() -> u64 {
    5000
}

#[derive(Clone, Debug, Deserialize)]
pub struct RuntimeConfig {
    #[serde(default = "default_app_name")]
    pub app_name: String,
    #[serde(default = "default_app_env")]
    pub app_env: String,
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_database_url")]
    pub database_url: String,
    #[serde(default = "default_max_db_connections")]
    pub max_db_connections: u32,
    #[serde(default = "default_demo_mode")]
    pub demo_mode: bool,
    #[serde(default = "default_frontend_url")]
    pub frontend_url: String,
    #[serde(default = "default_session_cookie_name")]
    pub session_cookie_name: String,
    #[serde(default = "default_session_secret")]
    pub session_secret: String,
    #[serde(default = "default_session_ttl_hours")]
    pub session_ttl_hours: i64,
    #[serde(default = "default_worker_concurrency")]
    pub worker_concurrency: i32,
    #[serde(default = "default_queue_rate_limit_per_minute")]
    pub queue_rate_limit_per_minute: i32,
    #[serde(default = "default_queue_poll_interval_ms")]
    pub queue_poll_interval_ms: u64,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub google_redirect_uri: Option<String>,
    pub google_connector_redirect_uri: Option<String>,
    pub microsoft_client_id: Option<String>,
    pub microsoft_client_secret: Option<String>,
    pub microsoft_redirect_uri: Option<String>,
    pub openai_api_key: Option<String>,
    pub openai_model: Option<String>,
}

impl RuntimeConfig {
    pub fn from_env() -> Self {
        envy::from_env::<Self>().unwrap_or_else(|_| Self {
            app_name: default_app_name(),
            app_env: default_app_env(),
            host: default_host(),
            port: default_port(),
            database_url: default_database_url(),
            max_db_connections: default_max_db_connections(),
            demo_mode: default_demo_mode(),
            frontend_url: default_frontend_url(),
            session_cookie_name: default_session_cookie_name(),
            session_secret: default_session_secret(),
            session_ttl_hours: default_session_ttl_hours(),
            worker_concurrency: default_worker_concurrency(),
            queue_rate_limit_per_minute: default_queue_rate_limit_per_minute(),
            queue_poll_interval_ms: default_queue_poll_interval_ms(),
            google_client_id: None,
            google_client_secret: None,
            google_redirect_uri: None,
            google_connector_redirect_uri: None,
            microsoft_client_id: None,
            microsoft_client_secret: None,
            microsoft_redirect_uri: None,
            openai_api_key: None,
            openai_model: None,
        })
    }
}
