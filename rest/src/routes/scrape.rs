use crate::db::races::{Race, find_race_matches};
use crate::models::races::ScrapedRace;
use crate::models::{AppState, Datasource};
use axum::extract::Query;
use axum::http::StatusCode;
use axum::{Json, extract::State, response::IntoResponse};
use axum::{Router, routing::post};
use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use tokio::task;
use tracing::{error, info, instrument, warn};

pub fn scrape_routes() -> Router<AppState> {
    Router::new().route("/races", post(scrape_race))
}

#[derive(Deserialize, Debug)]
pub struct ScrapeRaceParams {
    race_id: String,
    source: Datasource,
}

#[derive(Serialize)]
struct ScrapeRaceResponse {
    scraped: ScrapedRace,
    matches: Vec<Race>,
}

#[instrument(skip(_state), fields(race_id = %params.race_id, source = %params.source))]
pub async fn scrape_race(
    State(_state): State<AppState>,
    Query(params): Query<ScrapeRaceParams>,
) -> impl IntoResponse {
    let race_id = params.race_id.clone();
    let source = params.source.to_string();

    if params.race_id.is_empty() {
        warn!("Received empty race_id");
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Invalid 'race_id'" })),
        )
            .into_response();
    }

    let start = std::time::Instant::now();
    info!("Handing over to Python...");
    let result = task::spawn_blocking(move || {
        Python::attach(|py| {
            let rscraping = py.import("rscraping").map_err(|e| e.to_string())?;

            let race_obj = rscraping
                .call_method1("find_race", (race_id, source.to_lowercase(), false))
                .map_err(|e| e.to_string())?;

            let json_str: String = race_obj
                .call_method0("to_json")
                .map_err(|e| e.to_string())?
                .extract::<String>()
                .map_err(|e| e.to_string())?;

            let race_data: ScrapedRace =
                serde_json::from_str(&json_str).map_err(|e| e.to_string())?;

            Ok::<ScrapedRace, String>(race_data)
        })
    })
    .await
    .unwrap();
    info!(duration = ?start.elapsed(), "Python work completed");

    // TODO: Handle errors more gracefully, e.g., by distinguishing between different error types
    // TODO: Consider caching results to avoid repeated scraping of the same race
    // TODO: Return db matches for scraped data

    match result {
        Ok(race) => {
            let matches = find_race_matches(&race);
            let response = ScrapeRaceResponse {
                scraped: race,
                matches: matches,
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(e) => {
            error!("Scrape failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    }
}
