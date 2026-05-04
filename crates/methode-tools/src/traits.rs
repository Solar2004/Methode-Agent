use async_trait::async_trait;
use serde_json::Value;

/// MCP-compliant content block types.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ContentBlock {
    Text {
        text: String,
    },
    Resource {
        resource: ResourceContent,
    },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceContent {
    pub uri: String,
    pub mime_type: Option<String>,
    pub text: Option<String>,
    pub blob: Option<String>,
}

/// Result returned by every tool, matching MCP content format.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolResult {
    pub content: Vec<ContentBlock>,
    pub is_error: bool,
}

impl ToolResult {
    pub fn success(text: impl Into<String>) -> Self {
        Self {
            content: vec![ContentBlock::Text { text: text.into() }],
            is_error: false,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            content: vec![ContentBlock::Text { text: text.into() }],
            is_error: true,
        }
    }
}

/// Input parameters for a tool call.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: Value,
}

/// The Tool trait — every tool implements this.
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> Value;
    async fn execute(&self, params: Value) -> ToolResult;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_result_success_creates_correct_format() {
        let result = ToolResult::success("hello world");
        assert!(!result.is_error);
        assert_eq!(result.content.len(), 1);
        match &result.content[0] {
            ContentBlock::Text { text } => assert_eq!(text, "hello world"),
            _ => panic!("expected Text variant"),
        }
    }

    #[test]
    fn tool_result_error_creates_correct_format() {
        let result = ToolResult::error("something went wrong");
        assert!(result.is_error);
        assert_eq!(result.content.len(), 1);
        match &result.content[0] {
            ContentBlock::Text { text } => assert_eq!(text, "something went wrong"),
            _ => panic!("expected Text variant"),
        }
    }

    #[test]
    fn tool_result_serialization_round_trip() {
        let original = ToolResult::success("test data");
        let json = serde_json::to_string(&original).unwrap();
        let deserialized: ToolResult = serde_json::from_str(&json).unwrap();
        assert!(!deserialized.is_error);
        assert_eq!(deserialized.content.len(), 1);
    }

    #[test]
    fn tool_result_error_round_trip() {
        let original = ToolResult::error("error msg");
        let json = serde_json::to_string(&original).unwrap();
        let deserialized: ToolResult = serde_json::from_str(&json).unwrap();
        assert!(deserialized.is_error);
    }

    #[test]
    fn tool_result_success_named() {
        let result = ToolResult::success("ok");
        assert_eq!(result.is_error, false);
        assert_eq!(result.content.len(), 1);
    }

    #[test]
    fn tool_result_error_named() {
        let result = ToolResult::error("fail");
        assert_eq!(result.is_error, true);
        assert_eq!(result.content.len(), 1);
    }
}
