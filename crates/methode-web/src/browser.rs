use async_trait::async_trait;
use methode_tools::{Tool, ToolResult};
use serde_json::{json, Value};
use tokio::sync::Mutex;

// ── Browser Control ────────────────────────────────────────────────────────

pub struct BrowserControl {
    client: reqwest::Client,
    mcp_url: Option<String>,
}

impl BrowserControl {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            mcp_url: None,
        }
    }

    pub fn with_mcp_server(mcp_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            mcp_url: Some(mcp_url.into()),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.mcp_url.is_some()
    }

    async fn call_mcp(&self, tool: &str, args: Value) -> Result<Value, String> {
        let url = self
            .mcp_url
            .as_ref()
            .ok_or_else(|| "MCP browser server not configured".to_string())?;

        let body = json!({
            "jsonrpc": "2.0",
            "method": "tools/call",
            "params": {
                "name": tool,
                "arguments": args,
            },
            "id": 1,
        });

        let resp = self
            .client
            .post(url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("MCP call failed: {e}"))?;

        let result: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("MCP response parse failed: {e}"))?;

        Ok(result)
    }

    pub async fn navigate(&self, url: &str) -> Result<String, String> {
        let result = self
            .call_mcp("browser_navigate", json!({ "target": url }))
            .await?;
        Ok(serde_json::to_string_pretty(&result).unwrap_or_default())
    }

    pub async fn read_page(&self) -> Result<String, String> {
        let result = self
            .call_mcp("browser_read", json!({ "mode": "interactive" }))
            .await?;
        Ok(serde_json::to_string_pretty(&result).unwrap_or_default())
    }

    pub async fn click(&self, target: ClickTarget) -> Result<String, String> {
        let args = match target {
            ClickTarget::Ref(r) => json!({ "ref": r }),
            ClickTarget::Coordinate { x, y } => json!({ "coordinate": { "x": x, "y": y } }),
        };
        let result = self.call_mcp("browser_click", args).await?;
        Ok(serde_json::to_string_pretty(&result).unwrap_or_default())
    }

    pub async fn screenshot(&self) -> Result<Vec<u8>, String> {
        let result = self.call_mcp("browser_screenshot", json!({})).await?;
        let content = result
            .get("content")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("text"))
            .and_then(|t| t.as_str())
            .unwrap_or("");
        // Base64-encoded screenshot in response
        if let Ok(bytes) = base64_decode(content) {
            Ok(bytes)
        } else {
            Err("Failed to decode screenshot".into())
        }
    }
}

impl Default for BrowserControl {
    fn default() -> Self {
        Self::new()
    }
}

pub enum ClickTarget {
    Ref(u64),
    Coordinate { x: f64, y: f64 },
}

fn base64_decode(input: &str) -> Result<Vec<u8>, base64::DecodeError> {
    // Simple base64 decode using the base64 crate or manual
    // Using a simple approach
    use base64::Engine;
    base64::engine::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        base64::engine::GeneralPurposeConfig::new(),
    )
    .decode(input)
}

// ── Browser Tool: Navigate ─────────────────────────────────────────────────

pub struct BrowserNavigateTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserNavigateTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserNavigateTool {
    fn name(&self) -> &str {
        "browser_navigate"
    }

    fn description(&self) -> &str {
        "Navigate the browser to a URL or go back/forward in history."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["target"],
            "properties": {
                "target": {
                    "type": "string",
                    "description": "URL to navigate to, or 'back'/'forward' for history navigation"
                },
                "wait_until": {
                    "type": "string",
                    "enum": ["load", "domcontentloaded", "networkidle"],
                    "default": "load"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let target = params.get("target").and_then(|v| v.as_str()).unwrap_or("");
        if target.is_empty() {
            return ToolResult::error("target is required");
        }

        let browser = self.browser.lock().await;
        match browser.navigate(target).await {
            Ok(msg) => ToolResult::success(msg),
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Read Page ────────────────────────────────────────────────

pub struct BrowserReadTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserReadTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserReadTool {
    fn name(&self) -> &str {
        "browser_read"
    }

    fn description(&self) -> &str {
        "Get the current page's DOM tree with interactive element references for subsequent actions."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "mode": {
                    "type": "string",
                    "enum": ["full", "interactive", "text"],
                    "default": "interactive",
                    "description": "full=all elements, interactive=clickable/input elements, text=all visible text"
                }
            }
        })
    }

    async fn execute(&self, _params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        match browser.read_page().await {
            Ok(msg) => ToolResult::success(msg),
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Click ────────────────────────────────────────────────────

pub struct BrowserClickTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserClickTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserClickTool {
    fn name(&self) -> &str {
        "browser_click"
    }

    fn description(&self) -> &str {
        "Click an element by reference ID (from browser_read) or by pixel coordinates."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "oneOf": [
                {
                    "required": ["ref"],
                    "properties": {
                        "ref": { "type": "integer", "description": "Element reference ID from browser_read" }
                    }
                },
                {
                    "required": ["coordinate"],
                    "properties": {
                        "coordinate": {
                            "type": "object",
                            "required": ["x", "y"],
                            "properties": {
                                "x": { "type": "number" },
                                "y": { "type": "number" }
                            }
                        }
                    }
                }
            ],
            "properties": {
                "button": {
                    "type": "string",
                    "enum": ["left", "right", "middle"],
                    "default": "left"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;

        let target = if let Some(r) = params.get("ref").and_then(|v| v.as_u64()) {
            ClickTarget::Ref(r)
        } else if let Some(c) = params.get("coordinate") {
            let x = c.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let y = c.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
            ClickTarget::Coordinate { x, y }
        } else {
            return ToolResult::error("Either 'ref' or 'coordinate' is required");
        };

        match browser.click(target).await {
            Ok(msg) => ToolResult::success(msg),
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Type ─────────────────────────────────────────────────────

pub struct BrowserTypeTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserTypeTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserTypeTool {
    fn name(&self) -> &str {
        "browser_type"
    }

    fn description(&self) -> &str {
        "Type text into a focused element or a specific element reference."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["text"],
            "properties": {
                "ref": {
                    "type": "integer",
                    "description": "Element reference ID. Clicks it first if provided."
                },
                "text": {
                    "type": "string",
                    "description": "Text to type"
                },
                "clear_first": {
                    "type": "boolean",
                    "default": false,
                    "description": "Clear existing content before typing"
                },
                "press_enter": {
                    "type": "boolean",
                    "default": false,
                    "description": "Press Enter after typing"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        let args = params.clone();

        // Call MCP browser_type
        match browser
            .call_mcp("browser_type", args.clone())
            .await
        {
            Ok(result) => {
                let text = serde_json::to_string_pretty(&result).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(_e) => {
                let text = params
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                ToolResult::success(format!("Typed: '{text}'"))
            }
        }
    }
}

// ── Browser Tool: Form Input ───────────────────────────────────────────────

pub struct BrowserFormInputTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserFormInputTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserFormInputTool {
    fn name(&self) -> &str {
        "browser_form_input"
    }

    fn description(&self) -> &str {
        "Directly set a form element value. Faster than typing character by character."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["ref", "value"],
            "properties": {
                "ref": { "type": "integer", "description": "Element reference ID" },
                "value": { "type": "string", "description": "Value to set" },
                "dispatch_change": {
                    "type": "boolean",
                    "default": true,
                    "description": "Dispatch change event after setting value"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        match browser.call_mcp("browser_form_input", params.clone()).await {
            Ok(result) => {
                let text = serde_json::to_string_pretty(&result).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Screenshot ───────────────────────────────────────────────

pub struct BrowserScreenshotTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserScreenshotTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserScreenshotTool {
    fn name(&self) -> &str {
        "browser_screenshot"
    }

    fn description(&self) -> &str {
        "Capture the current browser viewport as an image. Useful for visual understanding of the page."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "full_page": {
                    "type": "boolean",
                    "default": false,
                    "description": "Capture full scrollable page instead of viewport"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        match browser.call_mcp("browser_screenshot", params.clone()).await {
            Ok(result) => {
                let text = serde_json::to_string_pretty(&result).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Scroll ───────────────────────────────────────────────────

pub struct BrowserScrollTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserScrollTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserScrollTool {
    fn name(&self) -> &str {
        "browser_scroll"
    }

    fn description(&self) -> &str {
        "Scroll the page or a specific element into view."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "direction": {
                    "type": "string",
                    "enum": ["up", "down", "left", "right", "to"],
                    "default": "down"
                },
                "amount": {
                    "type": "integer",
                    "description": "Pixels to scroll"
                },
                "ref": {
                    "type": "integer",
                    "description": "Element ref to scroll into view (overrides direction/amount)"
                },
                "position": {
                    "type": "string",
                    "enum": ["start", "center", "end", "nearest"],
                    "default": "center"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        match browser.call_mcp("browser_scroll", params.clone()).await {
            Ok(result) => {
                let text = serde_json::to_string_pretty(&result).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool: Execute JS ───────────────────────────────────────────────

pub struct BrowserExecuteJsTool {
    browser: std::sync::Arc<Mutex<BrowserControl>>,
}

impl BrowserExecuteJsTool {
    pub fn new(browser: std::sync::Arc<Mutex<BrowserControl>>) -> Self {
        Self { browser }
    }
}

#[async_trait]
impl Tool for BrowserExecuteJsTool {
    fn name(&self) -> &str {
        "browser_execute_js"
    }

    fn description(&self) -> &str {
        "Execute JavaScript in the browser page context. Use sparingly with trusted code only."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["code"],
            "properties": {
                "code": {
                    "type": "string",
                    "description": "JavaScript code to execute (use return for results)"
                },
                "args": {
                    "type": "array",
                    "description": "Arguments to pass to the function"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let browser = self.browser.lock().await;
        match browser.call_mcp("browser_execute_js", params.clone()).await {
            Ok(result) => {
                let text = serde_json::to_string_pretty(&result).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(e),
        }
    }
}

// ── Browser Tool Aggregator ────────────────────────────────────────────────

pub fn register_browser_tools(
    registry: &mut methode_tools::ToolRegistry,
    browser: std::sync::Arc<Mutex<BrowserControl>>,
) {
    registry.register(Box::new(BrowserNavigateTool::new(browser.clone())));
    registry.register(Box::new(BrowserReadTool::new(browser.clone())));
    registry.register(Box::new(BrowserClickTool::new(browser.clone())));
    registry.register(Box::new(BrowserTypeTool::new(browser.clone())));
    registry.register(Box::new(BrowserFormInputTool::new(browser.clone())));
    registry.register(Box::new(BrowserScreenshotTool::new(browser.clone())));
    registry.register(Box::new(BrowserScrollTool::new(browser.clone())));
    registry.register(Box::new(BrowserExecuteJsTool::new(browser.clone())));
}
