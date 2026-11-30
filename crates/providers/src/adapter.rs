use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use super::{ChatMessage, ProviderConfig};
use core::types::ModelInfo;

/// OpenAI-compatible HTTP adapter. Used by APInex and any custom base URL.
pub struct OpenAICompatibleAdapter {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
}

#[derive(Debug, Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage>,
    temperature: f32,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ModelListResponse {
    data: Vec<ModelItem>,
}

#[derive(Debug, Deserialize)]
struct ModelItem {
    id: String,
}

impl OpenAICompatibleAdapter {
    pub async fn new(base_url: String, api_key: String) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()?;
        info!("OpenAICompatibleAdapter created for {}", base_url);
        Ok(Self { client, base_url, api_key })
    }

    pub async fn chat(&self, model_id: &str, messages: &[ChatMessage]) -> anyhow::Result<String> {
        let url = format!("{}/chat/completions", self.base_url);
        debug!("POST {} model={}", url, model_id);

        let req = ChatCompletionRequest {
            model: model_id,
            messages: messages.to_vec(),
            temperature: 0.7,
            stream: false,
        };

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&req)
            .send()
            .await?
            .error_for_status()?;

        let text = resp.text().await?;
        debug!("response length: {}", text.len());

        let parsed: ChatCompletionResponse = serde_json::from_str(&text)?;
        Ok(parsed
            .choices
            .into_iter()
            .map(|c| c.message.content)
            .collect::<Vec<_>>()
            .join("\n"))
    }

    pub async fn list_models(&self) -> anyhow::Result<Vec<core::types::ModelInfo>> {
        let url = format!("{}/models", self.base_url);
        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;

        let parsed: ModelListResponse = resp.json().await?;
        Ok(parsed
            .data
            .into_iter()
            .map(|m| core::types::ModelInfo {
                id: m.id,
                name: m.id.clone(),
                context_window: 0, // unknown until provider returns metadata
                cost_input_per_1m: None,
                cost_output_per_1m: None,
                supports_tools: false,
                supports_vision: false,
            })
            .collect())
    }
}
