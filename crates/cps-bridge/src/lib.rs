//! GEB-L3
//! Input: shared AppState with ProfileStore and config paths
//! Output: axum Router mounted at 127.0.0.1:57331
//! Pos: crates/cps-bridge crate root

mod routes;
mod server;
mod state;

pub use routes::router;
pub use server::serve;
pub use state::AppState;