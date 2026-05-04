# Web Interaction Research

## Overview
Research into technologies for Methode's web access layer:
- **MCP Protocol** — standardized tool interface for AI agents
- **Playwright** — browser automation for web interaction
- **Tavily API** — web search for agents
- **Exa API** — research-grade web data

---

## 1. MCP Protocol (Model Context Protocol)

### What It Is
Open standard for connecting AI applications to external systems (tools, data sources, prompts). Created by Anthropic. Think "USB-C for AI apps."

### Architecture
- **Host** → AI application (e.g., Claude Desktop, our Rust agent)
- **Client** → per-connection component (one per MCP server)
- **Server** → exposes Tools, Resources, Prompts via JSON-RPC 2.0

### Transports
- **STDIO** — local process-to-process (stdin/stdout)
- **Streamable HTTP** — remote servers (HTTP POST + SSE)

### Core Primitives (Server-side)
| Primitive | Purpose | Methods |
|-----------|---------|---------|
| **Tools** | Executable functions (API calls, DB queries) | `tools/list`, `tools/call` |
| **Resources** | Contextual data (file contents, DB records) | `resources/list`, `resources/read` |
| **Prompts** | Reusable interaction templates | `prompts/list`, `prompts/get` |

### Core Primitives (Client-side)
| Primitive | Purpose |
|-----------|---------|
| **Sampling** | Servers request LLM completions from the host |
| **Elicitation** | Servers request user input/confirmation |

### Why It Matters for Methode
- **Standardized tool interface** — define browser access, web search, data queries as MCP tools
- **Rust SDK available** — MCP has official SDK support; community Rust implementations exist
- **Protocol maturity** — 2025-11-25 spec with active SEP process
- **Extensible** — can add custom tools (Tavily search, Exa search, Playwright control) as MCP servers

### Reference
- Spec: https://modelcontextprotocol.io/specification/latest
- Architecture: https://modelcontextprotocol.io/docs/learn/architecture
- Rust SDK status: Tier 3 (community-maintained)

---

## 2. Playwright Browser Automation

### Overview
Playwright is Microsoft's browser automation framework. Methode needs it for:
- Filling forms, clicking buttons on web pages
- Scraping dynamic content
- Automated web tasks

### Rust Support
**No official Rust SDK.** Options for Rust projects:

| Approach | Pros | Cons |
|----------|------|------|
| `headless_chrome` crate | Pure Rust, no Node dependency | Only Chrome, less mature |
| `fantoccini` crate | WebDriver-based, multi-browser | Requires WebDriver binary |
| Playwright CLI via subprocess | Full Playwright power | Node.js dependency, subprocess overhead |
| MCP browser server | Standardized, works with any client | Requires MCP server running separately |

### Recommended Approach
Use the **MCP browser server** (`@anthropic/mcp-browser` or similar) — run it as a sidecar process that Methode's agent talks to via MCP protocol. This gives us:
- Full Playwright capabilities without Rust SDK limitations
- Standardized interface (same protocol as other tools)
- Clean separation of concerns

### Anthropic's Browser Use Demo (Reference Implementation)
- **Repo**: `anthropics/claude-quickstarts/browser-use-demo`
- **Stack**: Python + Playwright + Streamlit
- **Key Pattern**: DOM-aware element targeting via `ref` identifiers (not brittle pixel coordinates)
- **Tools exposed**: navigate, click, type, scroll, form_input, read_page, screenshot, find
- **Architecture**:
  ```
  User → Streamlit UI → Claude API + Browser Tool → Playwright + Chromium → XVFB → VNC
  ```
- **Safety**: runs in Docker container, isolated browser, no credential exposure

### Key Pattern: DOM Element Referencing
Instead of coordinate-based clicking (which breaks on resize), the Anthropic demo uses JS utilities to:
1. Build a DOM tree with element references
2. Assign `ref` identifiers to interactive elements
3. Target actions by `ref` instead of pixel coordinates

### Reference
- Playwright docs: https://playwright.dev
- Anthropic browser-use-demo: https://github.com/anthropics/claude-quickstarts/tree/main/browser-use-demo

---

## 3. Tavily API

### Overview
Web search API designed for LLM agents. REST-based, simple auth (bearer token).

### Endpoints
| Endpoint | Purpose | Cost |
|----------|---------|------|
| `POST /search` | Search the web | 1-2 credits |
| `POST /extract` | Extract content from URLs | varies |
| `POST /crawl` | Crawl websites | varies |
| `POST /research` | Deep research with structured output | varies |

### Search Parameters
| Parameter | Options | Default |
|-----------|---------|---------|
| `search_depth` | basic, advanced, fast, ultra-fast | basic |
| `topic` | general, news, finance | general |
| `max_results` | 0-20 | 5 |
| `include_answer` | false, true/basic, advanced | false |
| `include_raw_content` | false, true/markdown, text | false |
| `time_range` | day, week, month, year | null |
| `include_domains`/`exclude_domains` | list | [] |

### Response Format
```json
{
  "query": "search query",
  "answer": "LLM-generated answer (if requested)",
  "results": [
    {
      "title": "Result Title",
      "url": "https://...",
      "content": "Relevant snippet",
      "score": 0.95,
      "raw_content": "Full page content (if requested)"
    }
  ],
  "response_time": 1.67
}
```

### Rust Integration
- **No official Rust SDK** — use `reqwest` with bearer token auth
- Simple REST calls, no complex SDK needed
- API key: header `Authorization: Bearer tvly-XXXXXXXX`

### Reference
- Docs: https://docs.tavily.com
- REST API: https://api.tavily.com
- Status: https://status.tavily.com

---

## 4. Exa API

### Overview
Research-grade search engine built for AIs. Also REST-based, uses `x-api-key` header.

### Search Types
| Type | Speed | Use Case |
|------|-------|----------|
| auto | ~1s | Default |
| instant | ~200ms | Real-time/chat |
| fast | ~450ms | Speed without quality loss |
| deep-lite | ~2-10s | Lightweight synthesized search |
| deep | 5-60s | Complex multi-step reasoning |
| deep-reasoning | 10-60s | Hard research tasks |

### Key Features
- **Highlights**: 10x token-efficient extracts (only relevant tokens)
- **Structured outputs**: extract JSON using `output_schema`
- **Custom indexes**: 1B+ people, 50M+ companies, 100M+ research papers
- **Contents API**: extract clean content from any URL via `/contents`

### Rust Integration
- **No official Rust SDK** — use `reqwest` with `x-api-key` header
- Same approach as Tavily: simple REST calls

### Reference
- Docs: https://exa.ai/docs
- Dashboard onboarding: https://dashboard.exa.ai/onboarding
- REST API: `POST https://api.exa.ai/search`

---

## Recommendations for Methode

### Architecture
```
Methode Agent (Rust)
  │
  ├── MCP Client Layer ────── MCP Browser Server (Playwright)
  │                              └── Chromium browser
  │
  ├── Web Search Module (Rust + reqwest)
  │      ├── Tavily API (POST https://api.tavily.com/search)
  │      └── Exa API (POST https://api.exa.ai/search)
  │
  └── Scraping Module
         ├── Direct HTTP (reqwest + scraper crate)
         └── MCP Browser (for JS-heavy sites)
```

### Tool Design
Expose web capabilities as MCP tools:
1. `web_search` — combines Tavily + Exa search
2. `web_extract` — extract content from URLs
3. `browser_action` — Playwright actions via MCP server
4. `web_scrape` — direct HTTP scraping
