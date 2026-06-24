//! GEB-L3
//! Input: GET /v1/status
//! Output: JSON health and active profile snapshot
//! Pos: crates/cps-bridge/src/routes/status.rs

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
pub struct StatusResponse {
    pub ok: bool,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/status", get(handler))
}

async fn handler() -> Json<StatusResponse> {
    Json(StatusResponse { ok: true })
}