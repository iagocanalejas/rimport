mod health;
mod scrape;

use axum::http::Method;
use axum::{Router, routing::get};
use sqlx::PgPool;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::models::AppState;

pub fn create_router(pool: PgPool) -> Router {
    let state = AppState::new(pool);

    // TODO: Configure CORS more securely for production use, e.g., by specifying allowed origins and headers
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    Router::new()
        .route("/health", get(health::check_health))
        .nest("/scrape", scrape::scrape_routes())
        .with_state(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}
