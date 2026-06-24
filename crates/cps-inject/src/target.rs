//! GEB-L3
//! Input: Codex process CDP /json/list targets
//! Output: injectable renderer page target id and websocket URL
//! Pos: crates/cps-inject/src/target.rs

#[derive(Debug, Clone)]
pub struct PageTarget {
    pub id: String,
    pub web_socket_url: String,
}

pub async fn find_codex_page_target(_debug_base: &str) -> anyhow::Result<PageTarget> {
    anyhow::bail!("not implemented: find_codex_page_target")
}