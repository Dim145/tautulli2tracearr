pub mod api_v2;

use std::sync::Arc;

use axum::Router;
use axum::routing::{any, get};
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::tracearr::TracearrClient;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub tracearr: Arc<TracearrClient>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/v2", any(api_v2::handle))
        .route("/", get(root))
        .route("/health", get(local_health))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

async fn root() -> &'static str {
    "tautulli2tracearr — Tautulli-compatible proxy in front of Tracearr.\nGET /api/v2?apikey=…&cmd=…"
}

async fn local_health() -> &'static str {
    "ok"
}
