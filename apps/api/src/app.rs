use axum::http::{HeaderValue, Method, header};
use axum::Router;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};

use crate::{routes, state::AppState};

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::COOKIE, header::ACCEPT, header::ORIGIN, header::HeaderName::from_static("x-session-token")])
        .allow_origin([
            HeaderValue::from_str(&state.config.frontend_url)
                .unwrap_or_else(|_| HeaderValue::from_static("http://127.0.0.1:4174")),
            HeaderValue::from_static("http://127.0.0.1:4174"),
            HeaderValue::from_static("http://localhost:4174"),
        ]);

    Router::new()
        .merge(routes::web::router())
        .nest("/api", routes::api::router())
        .nest("/api/v1", routes::api::router())
        .nest_service("/assets", ServeDir::new("public"))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
