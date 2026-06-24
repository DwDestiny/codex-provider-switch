//! GEB-L3
//! Input: POST /v1/switch and /v1/switch/official
//! Output: invokes cps-core switcher after backup
//! Pos: crates/cps-bridge/src/routes/switch.rs

use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct SwitchRequest {
    pub profile_id: String,
    pub model_id: String,
}

#[derive(Serialize)]
pub struct SwitchResponse {
    pub ok: bool,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/switch", post(to_api))
        .route("/v1/switch/official", post(to_official))
}

async fn to_api(Json(body): Json<SwitchRequest>) -> Json<SwitchResponse> {
    let _ = body;
    Json(SwitchResponse { ok: false })
}

async fn to_official() -> Json<SwitchResponse> {
    Json(SwitchResponse { ok: false })
}