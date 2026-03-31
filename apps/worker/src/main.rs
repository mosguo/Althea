use std::time::Duration;

use althea_core::config::RuntimeConfig;
use althea_services::jobs::JobService;
use sqlx::postgres::PgPoolOptions;
use tracing::{error, info};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "althea_worker=debug,sqlx=warn".into()),
        )
        .with_target(false)
        .compact()
        .init();

    let config = RuntimeConfig::from_env();
    let db = PgPoolOptions::new()
        .max_connections(config.max_db_connections)
        .connect(&config.database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    sqlx::migrate!("../../database/migrations")
        .run(&db)
        .await
        .expect("failed to run database migrations");

    let service = JobService::new(db.clone()).with_runtime(config.clone(), reqwest::Client::new());
    let poll_interval = Duration::from_millis(config.queue_poll_interval_ms);

    info!(
        service = %config.app_name,
        environment = %config.app_env,
        demo_mode = config.demo_mode,
        poll_interval_ms = config.queue_poll_interval_ms,
        "althea worker started"
    );

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                info!("worker received shutdown signal");
                break;
            }
            _ = tokio::time::sleep(poll_interval) => {
                if let Err(err) = run_worker_tick(&service, &config).await {
                    error!(error = %err, "worker tick failed");
                }
            }
        }
    }
}

async fn run_worker_tick(service: &JobService, config: &RuntimeConfig) -> Result<(), String> {
    let polled = service
        .poll_due_schedules(i64::from(config.worker_concurrency))
        .await
        .map_err(|err| err.to_string())?;
    if !polled.is_empty() {
        info!(count = polled.len(), "worker enqueued due schedules");
    }

    let settings = service
        .get_queue_settings("default", Some(config))
        .await
        .map_err(|err| err.to_string())?;

    if settings.is_paused {
        info!(queue = %settings.queue_name, "worker tick skipped because queue is paused");
        return Ok(());
    }

    for _ in 0..settings.concurrency {
        let processed = service
            .process_next(&settings.queue_name)
            .await
            .map_err(|err| err.to_string())?;

        let Some(result) = processed else {
            break;
        };

        info!(
            queue = %result.job.queue_name,
            job_id = %result.job.id,
            job_type = %result.job.job_type,
            status = %result.job.status,
            processed_at = %result.processed_at,
            "worker processed job"
        );
    }

    Ok(())
}
