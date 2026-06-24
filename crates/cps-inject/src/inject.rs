//! GEB-L3
//! Input: page target websocket URL and injector bundle source
//! Output: script registered for new documents and evaluated on current page
//! Pos: crates/cps-inject/src/inject.rs

use anyhow::Result;
use serde_json::json;

use crate::cdp::CdpSession;
use crate::target::PageTarget;

pub async fn inject_into_target(target: &PageTarget, script: &str) -> Result<()> {
    let mut session = CdpSession::connect(&target.web_socket_url).await?;
    session.call("Runtime.enable", json!({})).await?;
    session.call("Page.enable", json!({})).await?;
    session
        .call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": script }),
        )
        .await?;
    session
        .call(
            "Runtime.evaluate",
            json!({
                "expression": script,
                "awaitPromise": true,
                "returnByValue": false
            }),
        )
        .await?;
    Ok(())
}