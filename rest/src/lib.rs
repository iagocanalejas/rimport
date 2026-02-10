pub mod config;
pub mod db;
pub mod errors;
pub mod models;
pub mod routes;

use axum::Router;
use sqlx::PgPool;

// Function to build the app (used by main.rs AND integration tests)
pub fn app(pool: PgPool) -> Router {
    routes::create_router(pool)
}
