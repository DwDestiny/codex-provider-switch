//! GEB-L3
//! Input: Codex process CDP /json/list targets
//! Output: injectable renderer page target id and websocket URL
//! Pos: crates/cps-inject/src/target.rs

use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct PageTarget {
    pub id: String,
    pub title: String,
    pub web_socket_url: String,
}

#[derive(Debug, Deserialize)]
struct CdpTarget {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    title: String,
    url: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    web_socket_url: String,
}

pub async fn list_targets(debug_port: u16) -> Result<Vec<PageTarget>> {
    let url = format!("http://127.0.0.1:{debug_port}/json/list");
    let client = Client::builder()
        .no_proxy()
        .build()
        .context("build CDP http client")?;
    let raw = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("GET {url}"))?
        .error_for_status()
        .with_context(|| format!("CDP list failed: {url}"))?
        .text()
        .await?;
    let targets: Vec<CdpTarget> = serde_json::from_str(&raw).context("parse CDP targets")?;
    Ok(targets
        .into_iter()
        .filter(|t| t.kind == "page")
        .filter(is_codex_page)
        .map(|t| PageTarget {
            id: t.id,
            title: t.title,
            web_socket_url: t.web_socket_url,
        })
        .collect())
}

pub async fn find_codex_page_target(debug_port: u16) -> Result<PageTarget> {
    let pages = list_targets(debug_port).await?;
    if pages.is_empty() {
        anyhow::bail!("no injectable Codex page on port {debug_port}");
    }
    Ok(pages
        .iter()
        .find(|p| !p.title.is_empty())
        .unwrap_or(&pages[0])
        .clone())
}

fn is_codex_page(target: &CdpTarget) -> bool {
    let hay = format!("{} {}", target.title, target.url).to_lowercase();
    hay.contains("codex")
        || target.url.starts_with("app://")
        || target.url.contains("localhost")
        || !target.title.is_empty()
}

pub async fn cdp_port_open(debug_port: u16) -> bool {
    list_targets(debug_port).await.is_ok()
}