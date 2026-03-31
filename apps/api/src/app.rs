use axum::Router;
use tower_http::{services::ServeDir, trace::TraceLayer};

use crate::{routes, state::AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(routes::web::router())
        .nest("/api", routes::api::router())
        .nest("/api/v1", routes::api::router())
        .nest_service("/assets", ServeDir::new("public"))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
