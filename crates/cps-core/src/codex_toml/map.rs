//! GEB-L3
//! Input: ApiProfile + resolved api key
//! Output: toml_edit mutations for model_provider block
//! Pos: crates/cps-core/src/codex_toml/map.rs

use toml_edit::{DocumentMut, Item, Table, Value};

use crate::profile::{ApiProfile, Protocol};

pub fn apply_api_provider(doc: &mut DocumentMut, profile: &ApiProfile, api_key: &str, model_id: &str) {
    doc["model"] = value_string(model_id);
    doc["model_provider"] = value_string(&profile.id);

    let provider_key = format!("model_providers.{}", profile.id);
    let mut table = Table::new();
    table["name"] = value_string(&profile.display_name);
    table["wire_api"] = value_string(wire_api(profile.protocol));
    table["requires_openai_auth"] = value_bool(true);
    table["base_url"] = value_string(&profile.base_url);
    table["experimental_bearer_token"] = value_string(api_key);
    doc[&provider_key] = Item::Table(table);
}

pub fn apply_official(doc: &mut DocumentMut, model_id: &str, managed_provider_ids: &[String]) {
    doc["model"] = value_string(model_id);
    if doc.contains_key("model_provider") {
        doc.as_table_mut().remove("model_provider");
    }
    for id in managed_provider_ids {
        let key = format!("model_providers.{id}");
        if doc.contains_key(&key) {
            doc.as_table_mut().remove(&key);
        }
    }
}

fn wire_api(protocol: Protocol) -> &'static str {
    match protocol {
        Protocol::Responses => "responses",
        Protocol::ChatCompletions => "chat",
    }
}

fn value_string(s: &str) -> Item {
    Item::Value(Value::from(s))
}

fn value_bool(b: bool) -> Item {
    Item::Value(Value::from(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{ApiProfile, ProfileKind, ProfileModel, Protocol};

    #[test]
    fn maps_api_provider_block() {
        let mut doc = "model = \"gpt-5.5\"\n".parse::<DocumentMut>().unwrap();
        let profile = ApiProfile {
            kind: ProfileKind::Api,
            id: "ollama".into(),
            display_name: "Ollama".into(),
            base_url: "https://ollama.com/v1".into(),
            api_key: "sk-x".into(),
            protocol: Protocol::Responses,
            models: vec![ProfileModel {
                id: "glm".into(),
                label: "GLM".into(),
            }],
        };
        apply_api_provider(&mut doc, &profile, "token", "glm");
        assert_eq!(doc["model"].as_str(), Some("glm"));
        assert_eq!(doc["model_provider"].as_str(), Some("ollama"));
        assert_eq!(
            doc["model_providers.ollama"]["wire_api"].as_str(),
            Some("responses")
        );
    }

    #[test]
    fn clears_managed_providers_on_official() {
        let mut doc = r#"
model = "glm"
model_provider = "ollama"

[model_providers.ollama]
base_url = "https://ollama.com/v1"
"#
        .parse::<DocumentMut>()
        .unwrap();
        apply_official(&mut doc, "gpt-5.5", &["ollama".into()]);
        assert_eq!(doc["model"].as_str(), Some("gpt-5.5"));
        assert!(!doc.contains_key("model_provider"));
        assert!(!doc.contains_key("model_providers.ollama"));
    }
}