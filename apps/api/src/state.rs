use althea_core::config::RuntimeConfig;
use reqwest::Client;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub config: RuntimeConfig,
    pub db: PgPool,
    pub http_client: Client,
}
