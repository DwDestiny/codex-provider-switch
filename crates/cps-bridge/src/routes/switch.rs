//! GEB-L3
//! Input: POST /v1/switch and /v1/switch/official
//! Output: invokes cps-core switcher after backup
//! Pos: crates/cps-bridge/src/routes/switch.rs

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use cps_core::profile::find_profile;
use cps_core::switcher::{switch_to_api, switch_to_official, SwitchToApiParams, SwitchToOfficialParams};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Deserialize)]
pub struct SwitchRequest {
    pub profile_id: String,
    pub model_id: String,
}

#[derive(Deserialize, Default)]
pub struct OfficialSwitchRequest {
    pub model_id: Option<String>,
}

#[derive(Serialize)]
pub struct SwitchResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/switch", post(to_api))
        .route("/v1/switch/official", post(to_official))
}

async fn to_api(
    State(state): State<AppState>,
    Json(body): Json<SwitchRequest>,
) -> Json<SwitchResponse> {
    match switch_api(&state, &body.profile_id, &body.model_id) {
        Ok(()) => Json(SwitchResponse {
            ok: true,
            error: None,
        }),
        Err(err) => Json(SwitchResponse {
            ok: false,
            error: Some(err.to_string()),
        }),
    }
}

async fn to_official(
    State(state): State<AppState>,
    body: Option<Json<OfficialSwitchRequest>>,
) -> Json<SwitchResponse> {
    let model_id = body
        .and_then(|Json(req)| req.model_id)
        .unwrap_or_else(|| "gpt-5.5".to_string());
    match switch_official(&state, &model_id) {
        Ok(()) => Json(SwitchResponse {
            ok: true,
            error: None,
        }),
        Err(err) => Json(SwitchResponse {
            ok: false,
            error: Some(err.to_string()),
        }),
    }
}

fn switch_api(state: &AppState, profile_id: &str, model_id: &str) -> anyhow::Result<()> {
    let inner = &state.inner;
    let profile = find_profile(&inner.profiles, profile_id)?;
    switch_to_api(SwitchToApiParams {
        config_path: &inner.codex_config_path,
        profile,
        model_id,
    })?;
    Ok(())
}

fn switch_official(state: &AppState, model_id: &str) -> anyhow::Result<()> {
    let inner = &state.inner;
    let managed: Vec<String> = inner.profiles.profiles.iter().map(|p| p.id.clone()).collect();
    switch_to_official(SwitchToOfficialParams {
        config_path: &inner.codex_config_path,
        model_id,
        managed_provider_ids: &managed,
    })?;
    Ok(())
}