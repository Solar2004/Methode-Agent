use async_trait::async_trait;

use crate::provider::{LlmBackend, LlmConfig, LlmError};

/// Anthropic Claude backend via Rig.
pub struct AnthropicBackend {
    #[allow(dead_code)]
    api_key: String,
}

impl AnthropicBackend {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

#[async_trait]
impl LlmBackend for AnthropicBackend {
    async fn complete(&self, system: &str, prompt: &str, config: &LlmConfig) -> Result<String, LlmError> {
        // Rig Anthropic integration
        // In production: rig::providers::anthropic::Client::new(&self.api_key)
        //                .completion_model(&config.model)
        //                .preamble(system)
        //                .prompt(prompt)
        //                .await
        //                .map_err(|e| LlmError::ApiError(e.to_string()))

        let _ = (system, prompt, config);
        Err(LlmError::Internal("Rig Anthropic backend not yet wired — use mock backend for testing".into()))
    }
}
