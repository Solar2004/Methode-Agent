//! methode-web — Web interaction: Tavily search, Exa research, Playwright browser control.

pub mod search;
pub mod browser;

pub use browser::{
    register_browser_tools, BrowserClickTool, BrowserControl, BrowserExecuteJsTool,
    BrowserFormInputTool, BrowserNavigateTool, BrowserReadTool, BrowserScreenshotTool,
    BrowserScrollTool, BrowserTypeTool, ClickTarget,
};
pub use search::{
    ExaClient, ExaResult, ExtractResult, SearchResult, TavilyClient, WebExtractTool, WebScrapeTool,
    WebSearch, WebSearchTool,
};
