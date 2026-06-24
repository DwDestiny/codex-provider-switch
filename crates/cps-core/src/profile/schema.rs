//! GEB-L3
//! Input: YAML bytes for profiles.yaml
//! Output: serde types for api profiles and model entries
//! Pos: crates/cps-core/src/profile/schema.rs

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileFile {
    pub version: u32,
    pub profiles: Vec<ApiProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiProfile {
    #[serde(default = "default_kind")]
    pub kind: ProfileKind,
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "baseUrl")]
    pub base_url: String,
    #[serde(rename = "apiKey")]
    pub api_key: String,
    pub protocol: Protocol,
    pub models: Vec<ProfileModel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileModel {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProfileKind {
    #[default]
    Api,
}

fn default_kind() -> ProfileKind {
    ProfileKind::Api
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Protocol {
    Responses,
    ChatCompletions,
}