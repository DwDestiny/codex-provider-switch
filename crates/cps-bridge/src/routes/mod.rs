//! GEB-L3
//! Input: AppState
//! Output: axum Router with /v1/* endpoints
//! Pos: crates/cps-bridge/src/routes

mod profiles;
mod status;
mod switch;

use axum::Router;

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(status::routes())
        .merge(profiles::routes())
        .merge(switch::routes())
        .with_state(state)
}