//! GEB-L3
//! Input: AppState and listen port
//! Output: running axum server on 127.0.0.1
//! Pos: crates/cps-bridge/src/server.rs

use std::net::SocketAddr;

use anyhow::Result;
use axum::http::{header, Method};
use tower_http::cors::{Any, CorsLayer};

use crate::routes::router;
use crate::state::AppState;

pub async fn serve(state: AppState, port: u16) -> Result<()> {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE]);
    let app = router(state).layer(cors);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("cps bridge listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}