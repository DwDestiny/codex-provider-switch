//! GEB-L3
//! Input: GET /v1/profiles
//! Output: flyout-ready profile and model list JSON
//! Pos: crates/cps-bridge/src/routes/profiles.rs

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
pub struct ProfilesResponse {
    pub profiles: Vec<ProfileDto>,
}

#[derive(Serialize)]
pub struct ProfileDto {
    pub id: String,
    pub display_name: String,
    pub models: Vec<ModelDto>,
}

#[derive(Serialize)]
pub struct ModelDto {
    pub id: String,
    pub label: String,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/profiles", get(handler))
}

async fn handler(State(state): State<AppState>) -> Json<ProfilesResponse> {
    let profiles = state
        .inner
        .profiles
        .profiles
        .iter()
        .map(|p| ProfileDto {
            id: p.id.clone(),
            display_name: p.display_name.clone(),
            models: p
                .models
                .iter()
                .map(|m| ModelDto {
                    id: m.id.clone(),
                    label: m.label.clone(),
                })
                .collect(),
        })
        .collect();
    Json(ProfilesResponse { profiles })
}