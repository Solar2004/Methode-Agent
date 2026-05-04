use async_trait::async_trait;
use methode_tools::{Tool, ToolResult};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_scrape_tool_input_schema_is_valid() {
        let schema = WebScrapeTool.input_schema();
        assert!(schema.get("type").and_then(|v| v.as_str()) == Some("object"));
        let props = schema.get("properties").and_then(|v| v.as_object());
        assert!(props.is_some());
        assert!(props.unwrap().contains_key("url"));
    }

    #[test]
    fn web_scrape_tool_empty_url_returns_error() {
        let tool = WebScrapeTool;
        let params = json!({});
        let result = tool.execute(params);
        // execute is async, need to block
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(tool.execute(json!({})));
        assert!(result.is_error);
        let text = format!("{:?}", result.content[0]);
        assert!(text.contains("url is required"));
    }

    #[test]
    fn web_scrape_tool_bad_url_returns_error() {
        let tool = WebScrapeTool;
        let params = json!({"url": "not-a-valid-url://"});
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(tool.execute(params));
        assert!(result.is_error);
    }

    #[test]
    fn web_search_tool_empty_query_returns_error() {
        let web = WebSearch::new(None, None);
        let tool = WebSearchTool::new(std::sync::Arc::new(web));
        let params = json!({});
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(tool.execute(params));
        assert!(result.is_error);
    }

    #[test]
    fn web_search_tool_input_schema_has_required_fields() {
        let web = WebSearch::new(None, None);
        let tool = WebSearchTool::new(std::sync::Arc::new(web));
        let schema = tool.input_schema();
        let required = schema.get("required").and_then(|v| v.as_array());
        assert!(required.is_some());
        assert!(required.unwrap().iter().any(|v| v == "query"));
    }
}

// ── Tavily Client ──────────────────────────────────────────────────────────

pub struct TavilyClient {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
}

impl TavilyClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key,
            base_url: "https://api.tavily.com".into(),
        }
    }

    pub async fn search(
        &self,
        query: &str,
        depth: &str,
        max_results: u8,
        include_answer: bool,
        topic: &str,
    ) -> Result<TavilyResponse, String> {
        let body = json!({
            "query": query,
            "search_depth": depth,
            "max_results": max_results,
            "include_answer": include_answer,
            "topic": topic,
        });

        let resp = self
            .client
            .post(format!("{}/search", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Tavily request failed: {e}"))?;

        resp.json::<TavilyResponse>()
            .await
            .map_err(|e| format!("Tavily parse failed: {e}"))
    }

    pub async fn extract(&self, urls: &[String]) -> Result<TavilyExtractResponse, String> {
        let body = json!({
            "urls": urls,
            "format": "markdown",
        });

        let resp = self
            .client
            .post(format!("{}/extract", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Tavily extract failed: {e}"))?;

        resp.json::<TavilyExtractResponse>()
            .await
            .map_err(|e| format!("Tavily extract parse failed: {e}"))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TavilyResponse {
    pub query: String,
    pub answer: Option<String>,
    pub results: Vec<TavilyResult>,
    pub response_time: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TavilyResult {
    pub title: String,
    pub url: String,
    pub content: String,
    pub score: f64,
    pub raw_content: Option<String>,
    pub published_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TavilyExtractResponse {
    pub results: Vec<TavilyExtractResult>,
}

#[derive(Debug, Deserialize)]
pub struct TavilyExtractResult {
    pub url: String,
    pub content: String,
}

// ── Exa Client ─────────────────────────────────────────────────────────────

pub struct ExaClient {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
}

impl ExaClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key,
            base_url: "https://api.exa.ai".into(),
        }
    }

    pub async fn search(&self, query: &str, depth: &str) -> Result<ExaResponse, String> {
        let body = json!({
            "query": query,
            "type": depth,
            "contents": {
                "highlights": true,
            },
        });

        let resp = self
            .client
            .post(format!("{}/search", self.base_url))
            .header("x-api-key", &self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Exa request failed: {e}"))?;

        resp.json::<ExaResponse>()
            .await
            .map_err(|e| format!("Exa parse failed: {e}"))
    }

    pub async fn contents(&self, urls: &[String]) -> Result<ExaContentsResponse, String> {
        let body = json!({
            "urls": urls,
            "text": true,
        });

        let resp = self
            .client
            .post(format!("{}/contents", self.base_url))
            .header("x-api-key", &self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Exa contents failed: {e}"))?;

        resp.json::<ExaContentsResponse>()
            .await
            .map_err(|e| format!("Exa contents parse failed: {e}"))
    }
}

#[derive(Debug, Deserialize)]
pub struct ExaResponse {
    pub results: Vec<ExaResult>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExaResult {
    pub title: String,
    pub url: String,
    pub highlights: Option<Vec<String>>,
    pub text: Option<String>,
    pub score: Option<f64>,
    pub published_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExaContentsResponse {
    pub results: Vec<ExaContentResult>,
}

#[derive(Debug, Deserialize)]
pub struct ExaContentResult {
    pub url: String,
    pub text: String,
}

// ── Unified Search ─────────────────────────────────────────────────────────

pub struct WebSearch {
    tavily: Option<TavilyClient>,
    exa: Option<ExaClient>,
}

impl WebSearch {
    pub fn new(tavily_api_key: Option<String>, exa_api_key: Option<String>) -> Self {
        Self {
            tavily: tavily_api_key.map(TavilyClient::new),
            exa: exa_api_key.map(ExaClient::new),
        }
    }

    pub async fn search(
        &self,
        query: &str,
        depth: Option<&str>,
        max_results: Option<u8>,
        topic: Option<&str>,
    ) -> Result<Vec<SearchResult>, String> {
        let depth = depth.unwrap_or("basic");
        let max_results = max_results.unwrap_or(5);
        let topic = topic.unwrap_or("general");

        let mut results = Vec::new();

        if let Some(tavily) = &self.tavily {
            let resp = tavily
                .search(query, depth, max_results, true, topic)
                .await?;
            let answer = resp.answer.unwrap_or_default();
            for r in resp.results {
                results.push(SearchResult {
                    title: r.title,
                    url: r.url,
                    content: r.content,
                    score: r.score,
                    source: "tavily".into(),
                    published_date: r.published_date,
                });
            }
            if !answer.is_empty() {
                results.push(SearchResult {
                    title: "Summary".into(),
                    url: String::new(),
                    content: answer,
                    score: 1.0,
                    source: "tavily".into(),
                    published_date: None,
                });
            }
        }

        if results.is_empty() {
            if let Some(exa) = &self.exa {
                let exa_depth = if depth == "deep" { "deep" } else { "auto" };
                let resp = exa.search(query, exa_depth).await?;
                for r in resp.results {
                    let content = r
                        .highlights
                        .and_then(|h| h.first().cloned())
                        .unwrap_or_default();
                    results.push(SearchResult {
                        title: r.title,
                        url: r.url,
                        content,
                        score: r.score.unwrap_or(0.5),
                        source: "exa".into(),
                        published_date: r.published_date,
                    });
                }
            }
        }

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(max_results as usize);
        Ok(results)
    }

    pub async fn extract(&self, urls: &[String]) -> Result<Vec<ExtractResult>, String> {
        let mut results = Vec::new();

        if let Some(tavily) = &self.tavily {
            let resp = tavily.extract(urls).await?;
            for r in resp.results {
                results.push(ExtractResult {
                    url: r.url,
                    content: r.content,
                    source: "tavily".into(),
                });
            }
        }

        if results.is_empty() {
            if let Some(exa) = &self.exa {
                let resp = exa.contents(urls).await?;
                for r in resp.results {
                    results.push(ExtractResult {
                        url: r.url,
                        content: r.text,
                        source: "exa".into(),
                    });
                }
            }
        }

        Ok(results)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub content: String,
    pub score: f64,
    pub source: String,
    pub published_date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtractResult {
    pub url: String,
    pub content: String,
    pub source: String,
}

// ── MCP Tools ──────────────────────────────────────────────────────────────

pub struct WebSearchTool {
    web: std::sync::Arc<WebSearch>,
}

impl WebSearchTool {
    pub fn new(web: std::sync::Arc<WebSearch>) -> Self {
        Self { web }
    }
}

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }

    fn description(&self) -> &str {
        "Search the web for current information. Returns ranked results with snippets. Supports general, news, and finance topics. Use for fact-checking, research, and finding current data."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["query"],
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query"
                },
                "topic": {
                    "type": "string",
                    "enum": ["general", "news", "finance"],
                    "default": "general"
                },
                "depth": {
                    "type": "string",
                    "enum": ["basic", "advanced", "deep"],
                    "default": "basic"
                },
                "max_results": {
                    "type": "integer",
                    "minimum": 1,
                    "maximum": 20,
                    "default": 5
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let query = params.get("query").and_then(|v| v.as_str()).unwrap_or("");
        let topic = params
            .get("topic")
            .and_then(|v| v.as_str())
            .unwrap_or("general");
        let depth = params
            .get("depth")
            .and_then(|v| v.as_str())
            .unwrap_or("basic");
        let max_results = params
            .get("max_results")
            .and_then(|v| v.as_u64())
            .unwrap_or(5) as u8;

        if query.is_empty() {
            return ToolResult::error("query is required");
        }

        match self
            .web
            .search(query, Some(depth), Some(max_results), Some(topic))
            .await
        {
            Ok(results) => {
                let text = serde_json::to_string_pretty(&results).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(format!("Search failed: {e}")),
        }
    }
}

pub struct WebExtractTool {
    web: std::sync::Arc<WebSearch>,
}

impl WebExtractTool {
    pub fn new(web: std::sync::Arc<WebSearch>) -> Self {
        Self { web }
    }
}

#[async_trait]
impl Tool for WebExtractTool {
    fn name(&self) -> &str {
        "web_extract"
    }

    fn description(&self) -> &str {
        "Extract readable content from one or more URLs. Returns cleaned markdown or text. Supports up to 5 URLs at once."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["urls"],
            "properties": {
                "urls": {
                    "type": "array",
                    "items": { "type": "string", "format": "uri" },
                    "minItems": 1,
                    "maxItems": 5,
                    "description": "URLs to extract content from"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let urls: Vec<String> = params
            .get("urls")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();

        if urls.is_empty() {
            return ToolResult::error("urls array is required with at least one URL");
        }

        match self.web.extract(&urls).await {
            Ok(results) => {
                let text = serde_json::to_string_pretty(&results).unwrap_or_default();
                ToolResult::success(text)
            }
            Err(e) => ToolResult::error(format!("Extract failed: {e}")),
        }
    }
}

// ── Web Scrape Tool ────────────────────────────────────────────────────────

pub struct WebScrapeTool;

#[async_trait]
impl Tool for WebScrapeTool {
    fn name(&self) -> &str {
        "web_scrape"
    }

    fn description(&self) -> &str {
        "Direct HTTP fetch and parse HTML from a URL. Use for static pages. For JavaScript-heavy sites, use the browser tools instead."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["url"],
            "properties": {
                "url": {
                    "type": "string",
                    "format": "uri",
                    "description": "URL to scrape"
                },
                "selector": {
                    "type": "string",
                    "description": "CSS selector to extract specific elements (empty = full body text)"
                },
                "attribute": {
                    "type": "string",
                    "description": "Extract specific attribute instead of text (e.g., 'href', 'src')"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let url = params
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let selector = params.get("selector").and_then(|v| v.as_str());
        let attribute = params.get("attribute").and_then(|v| v.as_str());

        if url.is_empty() {
            return ToolResult::error("url is required");
        }

        let client = reqwest::Client::new();
        let resp = match client.get(url).send().await {
            Ok(r) => r,
            Err(e) => return ToolResult::error(format!("HTTP request failed: {e}")),
        };

        let html = match resp.text().await {
            Ok(h) => h,
            Err(e) => return ToolResult::error(format!("Failed to read response body: {e}")),
        };

        let document = scraper::Html::parse_document(&html);

        let output = if let Some(sel) = selector {
            let sel_parsed = match scraper::Selector::parse(sel) {
                Ok(s) => s,
                Err(e) => return ToolResult::error(format!("Invalid CSS selector '{sel}': {e}")),
            };

            let mut results = Vec::new();
            for element in document.select(&sel_parsed) {
                if let Some(attr) = attribute {
                    if let Some(val) = element.value().attr(attr) {
                        results.push(val.to_string());
                    }
                } else {
                    results.push(element.text().collect::<Vec<_>>().join(" "));
                }
            }

            if results.is_empty() {
                "No elements matched the selector.".to_string()
            } else {
                results.join("\n---\n")
            }
        } else {
            document
                .root_element()
                .text()
                .collect::<Vec<_>>()
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };

        ToolResult::success(format!("Content from {url}:\n\n{output}"))
    }
}
