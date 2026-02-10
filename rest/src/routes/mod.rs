mod health;

use axum::{Router, routing::get};
use sqlx::PgPool;

use crate::models::AppState;

pub fn create_router(pool: PgPool) -> Router {
    let state = AppState::new(pool);
    Router::new()
        .route("/health", get(health::check_health))
        .with_state(state)
}
