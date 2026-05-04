//! methode-tools — Tool trait, MCP integration via rmcp, and tool registry.

pub mod registry;
pub mod traits;

pub use registry::{ToolRegistry, McpServer};
pub use traits::{Tool, ToolResult, ContentBlock, ToolCall};
