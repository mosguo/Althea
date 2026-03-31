use axum::{Router, extract::State, response::Html, routing::get};

use crate::{state::AppState, views::landing_page};

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(index))
}

async fn index(State(state): State<AppState>) -> Html<String> {
    Html(landing_page(&state.config))
}
