pub mod adapter;
pub mod apinex;

use forge_core::types::{ModelInfo, ProviderConfig, ProviderProtocol};

pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn config(&self) -> &ProviderConfig;
    async fn list_models(&self) -> anyhow::Result<Vec<ModelInfo>>;
    async fn chat(
        &self,
        model_id: &str,
        messages: &[crate::ChatMessage],
    ) -> anyhow::Result<String>;
}

/// A message in a chat completion request.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

pub fn apinex_config() -> ProviderConfig {
    ProviderConfig {
        name: "apinex".into(),
        base_url: "https://api.apinex.bond/v1".into(),
        protocol: ProviderProtocol::OpenAICompatible,
        models: vec![
            ModelInfo {
                id: "free/deepseek-v4.1-flash".into(),
                name: "DeepSeek V4.1 Flash (Free)".into(),
                context_window: 1_000_000,
                cost_input_per_1m: Some(0.0),
                cost_output_per_1m: Some(0.0),
                supports_tools: true,
                supports_vision: false,
            },
            ModelInfo {
                id: "free/glm-5.3-flash".into(),
                name: "GLM 5.3 Flash (Free)".into(),
                context_window: 1_000_000,
                cost_input_per_1m: Some(0.0),
                cost_output_per_1m: Some(0.0),
                supports_tools: true,
                supports_vision: false,
            },
        ],
    }
}
