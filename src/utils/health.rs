use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use std::sync::Arc;

use crate::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub uptime_seconds: u64,
    pub version: String,
}

pub async fn health(State(state): State<Arc<AppState>>) -> (StatusCode, Json<HealthResponse>) {
    let uptime = state.start_time.elapsed();

    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok",
            uptime_seconds: uptime.as_secs(),
            version: state.version.clone(),
        }),
    )
}
