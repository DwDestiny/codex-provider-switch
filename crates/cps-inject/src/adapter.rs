//! GEB-L3
//! Input: Codex.app bundle version string
//! Output: CSS/DOM selectors for model dropdown injection
//! Pos: crates/cps-inject/src/adapter.rs

#[derive(Debug, Clone)]
pub struct AdapterManifest {
    pub codex_version: String,
    pub model_dropdown_selector: String,
}

#[allow(dead_code)]
pub fn select_adapter(codex_version: &str) -> Option<AdapterManifest> {
    let _ = codex_version;
    None
}