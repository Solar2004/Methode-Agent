use async_trait::async_trait;
use serde::de::DeserializeOwned;
use std::time::Duration;

/// Provider-agnostic LLM abstraction wrapping Rig.
pub struct LlmProvider {
    inner: Box<dyn LlmBackend>,
    config: LlmConfig,
}

pub struct LlmConfig {
    pub provider: String,
    pub model: String,
    pub max_retries: u32,
    pub timeout: Duration,
}

impl LlmProvider {
    pub fn new(backend: impl LlmBackend + 'static, config: LlmConfig) -> Self {
        Self {
            inner: Box::new(backend),
            config,
        }
    }

    pub async fn reason(&self, input: &str, context: &ReasoningContext) -> Result<AgentDecision, LlmError> {
        let system = context.build_system_prompt();
        let mut last_err = None;

        for attempt in 0..self.config.max_retries {
            match self
                .inner
                .complete(&system, input, &self.config)
                .await
            {
                Ok(response) => return Self::parse_decision(response),
                Err(e) => {
                    tracing::warn!(attempt, error = %e, "LLM call failed, retrying");
                    last_err = Some(e);
                    tokio::time::sleep(Duration::from_secs(1u64 << attempt)).await;
                }
            }
        }

        Err(last_err.unwrap_or(LlmError::Internal("max retries exceeded".into())))
    }

    pub async fn structured_output<T: DeserializeOwned>(
        &self,
        prompt: &str,
        schema: &str,
    ) -> Result<T, LlmError> {
        let full_prompt = format!(
            "You must respond with valid JSON matching this schema:\n{}\n\n{}",
            schema, prompt
        );
        let response = self.inner.complete("", &full_prompt, &self.config).await?;
        serde_json::from_str(&response).map_err(|e| LlmError::ParseError(e.to_string()))
    }

    fn parse_decision(raw: String) -> Result<AgentDecision, LlmError> {
        // Parse GOAP scratch_pad format: extract tool calls and final response
        let has_tool_calls = raw.contains("<tool_call>");
        Ok(AgentDecision {
            response_text: raw.clone(),
            tool_calls: if has_tool_calls {
                // Simple extraction — production version parses XML properly
                let calls: Vec<String> = raw
                    .split("<tool_call>")
                    .skip(1)
                    .filter_map(|s| s.split("</tool_call>").next())
                    .map(|s| s.trim().to_string())
                    .collect();
                Some(calls)
            } else {
                None
            },
        })
    }
}

#[derive(Debug, Clone)]
pub struct AgentDecision {
    pub response_text: String,
    pub tool_calls: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct ReasoningContext {
    pub base_prompt: String,
    pub goap_framework: String,
    pub skills_index: String,
    pub memory_context: String,
    pub member_profiles: String,
    pub current_state: String,
}

impl ReasoningContext {
    pub fn build_system_prompt(&self) -> String {
        format!(
            "{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}",
            self.base_prompt,
            self.goap_framework,
            self.skills_index,
            self.memory_context,
            self.member_profiles,
            self.current_state,
        )
    }
}

#[async_trait]
pub trait LlmBackend: Send + Sync {
    async fn complete(&self, system: &str, prompt: &str, config: &LlmConfig) -> Result<String, LlmError>;
}

#[derive(Debug)]
pub enum LlmError {
    ApiError(String),
    RateLimited,
    Timeout,
    ParseError(String),
    Internal(String),
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmError::ApiError(msg) => write!(f, "API error: {}", msg),
            LlmError::RateLimited => write!(f, "rate limited"),
            LlmError::Timeout => write!(f, "timeout"),
            LlmError::ParseError(msg) => write!(f, "parse error: {}", msg),
            LlmError::Internal(msg) => write!(f, "internal: {}", msg),
        }
    }
}

impl std::error::Error for LlmError {}
