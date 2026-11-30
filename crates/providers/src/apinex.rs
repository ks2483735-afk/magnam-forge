use crate::adapter::OpenAICompatibleAdapter;
use crate::{apinex_config, Provider};

/// First-class APInex adapter. Supports dynamic `/v1/models` discovery.
pub struct ApinexProvider {
    adapter: OpenAICompatibleAdapter,
    config: super::ProviderConfig,
}

impl ApinexProvider {
    pub async fn new(api_key: String) -> anyhow::Result<Self> {
        let config = apinex_config();
        let adapter = OpenAICompatibleAdapter::new(
            config.base_url.clone(),
            api_key,
        )
        .await?;
        Ok(Self { adapter, config })
    }
}

impl Provider for ApinexProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn config(&self) -> &super::ProviderConfig {
        &self.config
    }

    async fn list_models(&self) -> anyhow::Result<Vec<crate::core::types::ModelInfo>> {
        self.adapter.list_models().await
    }

    async fn chat(
        &self,
        model_id: &str,
        messages: &[crate::ChatMessage],
    ) -> anyhow::Result<String> {
        self.adapter.chat(model_id, messages).await
    }
}
