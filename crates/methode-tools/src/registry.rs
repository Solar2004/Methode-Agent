use std::collections::HashMap;
use std::sync::Arc;

use crate::traits::{Tool, ToolCall, ToolResult};

/// Registry of all available tools, exposed via MCP.
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        let name = tool.name().to_string();
        tracing::info!(tool = %name, "registered tool");
        self.tools.insert(name, tool);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    pub fn list_tools(&self) -> Vec<ToolInfo> {
        self.tools
            .values()
            .map(|t| ToolInfo {
                name: t.name().to_string(),
                description: t.description().to_string(),
                input_schema: t.input_schema(),
            })
            .collect()
    }

    pub async fn execute_tool_call(&self, call: &ToolCall) -> ToolResult {
        match self.get(&call.name) {
            Some(tool) => {
                tracing::info!(tool = %call.name, "executing tool");
                tool.execute(call.arguments.clone()).await
            }
            None => ToolResult::error(format!("Unknown tool: {}", call.name)),
        }
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// MCP server wrapper — exposes the tool registry over the MCP protocol via rmcp.
pub struct McpServer {
    #[allow(dead_code)]
    registry: Arc<ToolRegistry>,
}

impl McpServer {
    pub fn new(registry: Arc<ToolRegistry>) -> Self {
        Self { registry }
    }

    pub async fn serve(self, bind: &str) -> Result<(), Box<dyn std::error::Error>> {
        // rmcp server integration
        // In production: use rmcp::Service to expose tools as MCP resources
        tracing::info!(bind = %bind, "MCP server would start here");
        Ok(())
    }
}
