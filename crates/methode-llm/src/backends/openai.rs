use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::provider::{LlmBackend, LlmConfig, LlmError};

/// OpenAI-compatible chat completions backend.
///
/// Works with any API that supports the OpenAI chat completions format:
/// - OpenAI
/// - OpenCode Go API
/// - Azure OpenAI
/// - Ollama / vLLM / TGI (local)
/// - Anthropic via OpenAI-compatible wrapper
pub struct OpenAiBackend {
    api_key: String,
    base_url: String,
    client: reqwest::Client,
}

impl OpenAiBackend {
    pub fn new(api_key: String, base_url: String) -> Self {
        Self {
            api_key,
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .expect("valid reqwest client"),
        }
    }
}

#[async_trait]
impl LlmBackend for OpenAiBackend {
    async fn complete(&self, system: &str, prompt: &str, config: &LlmConfig) -> Result<String, LlmError> {
        let url = format!("{}/v1/chat/completions", self.base_url);

        let body = ChatRequest {
            model: config.model.clone(),
            messages: vec![
                Message {
                    role: "system".into(),
                    content: system.to_string(),
                },
                Message {
                    role: "user".into(),
                    content: prompt.to_string(),
                },
            ],
            temperature: Some(0.7),
            max_tokens: Some(4096),
        };

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    LlmError::Timeout
                } else {
                    LlmError::ApiError(e.to_string())
                }
            })?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();

        if !status.is_success() {
            return Err(LlmError::ApiError(format!("HTTP {}: {}", status.as_u16(), text)));
        }

        let chat_resp: ChatResponse = serde_json::from_str(&text)
            .map_err(|e| LlmError::ParseError(format!("JSON parse: {} — body: {}", e, text)))?;

        let content = chat_resp
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .ok_or_else(|| LlmError::ParseError("no choices in response".into()))?;

        Ok(content)
    }
}

// ── Request / Response types ──────────────────────────────────────────────

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ChoiceMessage,
}

#[derive(Deserialize)]
struct ChoiceMessage {
    content: Option<String>,
}
