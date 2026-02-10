use crate::models::AppState;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;

pub async fn check_health(State(state): State<AppState>) -> impl IntoResponse {
    let db_check = sqlx::query("SELECT 1").fetch_one(&state.db).await;
    match db_check {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({ "status": "healthy", "database": "connected" })),
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unhealthy", "database": "disconnected" })),
        ),
    }
}
