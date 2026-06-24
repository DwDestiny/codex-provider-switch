//! GEB-L3
//! Input: debug WebSocket URL and script source
//! Output: CDP commands for script injection lifecycle
//! Pos: crates/cps-inject/src/cdp.rs

#[derive(Debug)]
pub struct CdpClient {
    pub endpoint: String,
}

impl CdpClient {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
        }
    }

    pub async fn inject_script(&self, _source: &str) -> anyhow::Result<()> {
        Ok(())
    }
}