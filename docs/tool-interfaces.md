# Methode — MCP Tool Interface Design

All agent tools follow MCP protocol via `rmcp`. Each tool is an MCP `Tool` primitive with typed input/output schemas.

---

## 1. Web Tools

### 1.1 `web_search`

Search the web using Tavily (primary) + Exa (secondary for deep research).

```json
{
  "name": "web_search",
  "description": "Search the web for current information. Returns ranked results with snippets. Supports general, news, and finance topics.",
  "inputSchema": {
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
        "default": "basic",
        "description": "basic=fast, advanced=detailed, deep=multi-step Exa research"
      },
      "max_results": {
        "type": "integer",
        "minimum": 1,
        "maximum": 20,
        "default": 5
      },
      "include_answer": {
        "type": "boolean",
        "default": false,
        "description": "Include an LLM-generated answer summary"
      }
    }
  }
}
```

**Response**:
```json
{
  "content": [
    {
      "type": "text",
      "text": "Search results for '<query>'",
      "annotations": ["results_count: N", "source: tavily|exa"]
    }
  ],
  "results": [
    {
      "title": "Title",
      "url": "https://...",
      "content": "Relevant snippet",
      "score": 0.95,
      "published_date": "2026-04-01"
    }
  ],
  "answer": "LLM answer summary (if requested)"
}
```

### 1.2 `web_extract`

Extract clean content from one or more URLs.

```json
{
  "name": "web_extract",
  "description": "Extract readable content from URLs. Returns cleaned text/markdown. Supports batch extraction.",
  "inputSchema": {
    "type": "object",
    "required": ["urls"],
    "properties": {
      "urls": {
        "type": "array",
        "items": {"type": "string", "format": "uri"},
        "minItems": 1,
        "maxItems": 5,
        "description": "URLs to extract content from"
      },
      "format": {
        "type": "string",
        "enum": ["markdown", "text"],
        "default": "markdown"
      },
      "max_chars": {
        "type": "integer",
        "default": 10000,
        "description": "Max characters per URL"
      }
    }
  }
}
```

### 1.3 `web_scrape`

Direct HTTP scraping for simple static pages (no JS rendering).

```json
{
  "name": "web_scrape",
  "description": "Direct HTTP fetch and parse HTML. Use for static pages. For JS-heavy sites, use browser_navigate instead.",
  "inputSchema": {
    "type": "object",
    "required": ["url"],
    "properties": {
      "url": {"type": "string", "format": "uri"},
      "selector": {
        "type": "string",
        "description": "CSS selector to extract specific elements (empty = full body)"
      },
      "attribute": {
        "type": "string",
        "description": "Extract specific attribute instead of text (e.g., 'href', 'src')"
      }
    }
  }
}
```

---

## 2. Browser Tools

All browser actions go through an MCP Browser Server (Playwright sidecar).

### 2.1 `browser_navigate`

```json
{
  "name": "browser_navigate",
  "description": "Navigate the browser to a URL or go back/forward in history.",
  "inputSchema": {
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
        "default": "load",
        "description": "When to consider navigation complete"
      }
    }
  }
}
```

### 2.2 `browser_read`

Read page content as structured DOM tree with element references.

```json
{
  "name": "browser_read",
  "description": "Get the page's DOM tree with interactive element references. Filter by type or selector.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "mode": {
        "type": "string",
        "enum": ["full", "interactive", "text"],
        "default": "interactive",
        "description": "full=all elements, interactive=clickable/input elements only, text=all visible text"
      },
      "selector": {
        "type": "string",
        "description": "CSS selector to filter specific elements. Overrides mode."
      }
    }
  }
}
```

**Response** includes element `ref` IDs for subsequent click/type/form_input calls.

### 2.3 `browser_click`

```json
{
  "name": "browser_click",
  "description": "Click an element by reference ID or coordinates.",
  "inputSchema": {
    "type": "object",
    "oneOf": [
      {
        "required": ["ref"],
        "properties": {
          "ref": {
            "type": "integer",
            "description": "Element reference ID from browser_read"
          }
        }
      },
      {
        "required": ["coordinate"],
        "properties": {
          "coordinate": {
            "type": "object",
            "required": ["x", "y"],
            "properties": {
              "x": {"type": "number"},
              "y": {"type": "number"}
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
      },
      "modifiers": {
        "type": "array",
        "items": {"type": "string", "enum": ["Alt", "Control", "Meta", "Shift"]},
        "description": "Keyboard modifiers to hold during click"
      }
    }
  }
}
```

### 2.4 `browser_type`

```json
{
  "name": "browser_type",
  "description": "Type text into a focused element or element reference.",
  "inputSchema": {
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
  }
}
```

### 2.5 `browser_form_input`

```json
{
  "name": "browser_form_input",
  "description": "Directly set a form element value (faster than typing, works with dropdowns/datepickers).",
  "inputSchema": {
    "type": "object",
    "required": ["ref", "value"],
    "properties": {
      "ref": {"type": "integer"},
      "value": {"type": "string", "description": "Value to set on the element"},
      "dispatch_change": {
        "type": "boolean",
        "default": true,
        "description": "Dispatch change event after setting value"
      }
    }
  }
}
```

### 2.6 `browser_screenshot`

```json
{
  "name": "browser_screenshot",
  "description": "Capture the current browser viewport as an image for visual understanding.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "full_page": {
        "type": "boolean",
        "default": false,
        "description": "Capture full scrollable page instead of viewport"
      },
      "region": {
        "type": "object",
        "properties": {
          "x": {"type": "integer"},
          "y": {"type": "integer"},
          "width": {"type": "integer"},
          "height": {"type": "integer"}
        },
        "description": "Capture specific region of the page"
      }
    }
  }
}
```

### 2.7 `browser_scroll`

```json
{
  "name": "browser_scroll",
  "description": "Scroll the page or a specific element.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "direction": {
        "type": "string",
        "enum": ["up", "down", "left", "right", "to"],
        "default": "down"
      },
      "amount": {
        "type": "integer",
        "description": "Pixels to scroll. Ignored if direction='to'."
      },
      "ref": {
        "type": "integer",
        "description": "Element ref to scroll into view"
      },
      "position": {
        "type": "string",
        "enum": ["start", "center", "end", "nearest"],
        "default": "center",
        "description": "Scroll position when using ref"
      }
    }
  }
}
```

### 2.8 `browser_execute_js`

```json
{
  "name": "browser_execute_js",
  "description": "Execute JavaScript in the browser page context. Use sparingly and only with trusted code.",
  "inputSchema": {
    "type": "object",
    "required": ["code"],
    "properties": {
      "code": {
        "type": "string",
        "description": "JavaScript code to execute (use return for results)"
      },
      "args": {
        "type": "array",
        "description": "Arguments to pass to the function (if code is a function body)"
      }
    }
  }
}
```

---

## 3. Memory Tools

### 3.1 `memory_store`

```json
{
  "name": "memory_store",
  "description": "Store a fact, event, or observation in persistent memory. Memories are searchable via FTS5.",
  "inputSchema": {
    "type": "object",
    "required": ["content"],
    "properties": {
      "content": {
        "type": "string",
        "description": "The memory content to store"
      },
      "category": {
        "type": "string",
        "enum": ["fact", "event", "preference", "conversation", "learning", "observation"],
        "default": "observation"
      },
      "tags": {
        "type": "array",
        "items": {"type": "string"},
        "description": "Tags for categorization (e.g., ['member:luna', 'domain:health'])"
      },
      "importance": {
        "type": "integer",
        "minimum": 1,
        "maximum": 10,
        "default": 5,
        "description": "Importance score (10=critical, used for consolidation prioritization)"
      },
      "ttl": {
        "type": "string",
        "description": "Time-to-live (e.g., '24h', '7d', 'never'). Ephemeral memories auto-expire."
      }
    }
  }
}
```

### 3.2 `memory_search`

```json
{
  "name": "memory_search",
  "description": "Search across all stored memories using full-text search. Supports filtering by category, tags, and time range.",
  "inputSchema": {
    "type": "object",
    "required": ["query"],
    "properties": {
      "query": {"type": "string", "description": "Search terms (supports FTS5 syntax)"},
      "category": {"type": "string", "enum": ["fact", "event", "preference", "conversation", "learning", "observation"]},
      "tags": {
        "type": "array",
        "items": {"type": "string"},
        "description": "Filter by specific tags"
      },
      "limit": {"type": "integer", "default": 10, "maximum": 50},
      "sort_by": {
        "type": "string",
        "enum": ["relevance", "recency", "importance"],
        "default": "relevance"
      }
    }
  }
}
```

### 3.3 `memory_recall`

```json
{
  "name": "memory_recall",
  "description": "Recall recent session context and episodic memory for the current family member.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "member_id": {
        "type": "string",
        "description": "Filter memories for a specific family member"
      },
      "limit": {
        "type": "integer",
        "default": 20,
        "description": "Number of recent context items to recall"
      },
      "since": {
        "type": "string",
        "description": "ISO 8601 timestamp to recall from (defaults to session start)"
      }
    }
  }
}
```

### 3.4 `memory_forget`

```json
{
  "name": "memory_forget",
  "description": "Archive or soft-delete a specific memory by ID.",
  "inputSchema": {
    "type": "object",
    "required": ["memory_id"],
    "properties": {
      "memory_id": {"type": "integer"},
      "reason": {
        "type": "string",
        "description": "Why this memory is being removed (for audit trail)"
      }
    }
  }
}
```

---

## 4. Family Data Tools

### 4.1 `family_member_get`

```json
{
  "name": "family_member_get",
  "description": "Get a family member's profile, preferences, and current state.",
  "inputSchema": {
    "type": "object",
    "required": ["member_id"],
    "properties": {
      "member_id": {"type": "string", "description": "Member username or ID"},
      "include": {
        "type": "array",
        "items": {"type": "string", "enum": ["profile", "health", "diet", "objectives", "recent_activity"]},
        "default": ["profile"]
      }
    }
  }
}
```

### 4.2 `family_expense_log`

```json
{
  "name": "family_expense_log",
  "description": "Log a new expense or bill. Supports camera scan via OpenCode Go API.",
  "inputSchema": {
    "type": "object",
    "required": ["amount", "category"],
    "properties": {
      "amount": {"type": "number", "description": "Amount in local currency"},
      "category": {
        "type": "string",
        "enum": ["water", "gas", "electricity", "rent", "food", "transport", "hobbies", "medical", "utilitaries", "savings", "investments", "insurance", "other"]
      },
      "description": {"type": "string"},
      "member_id": {"type": "string", "description": "Who made/spent this (empty = global)"},
      "date": {"type": "string", "format": "date", "description": "Date of expense (defaults to today)"},
      "bill_image": {
        "type": "string",
        "description": "Base64-encoded bill image for AI scan (OpenCode Go API)"
      },
      "recurring": {
        "type": "object",
        "properties": {
          "frequency": {"type": "string", "enum": ["weekly", "monthly", "yearly"]},
          "next_due": {"type": "string", "format": "date"}
        }
      }
    }
  }
}
```

### 4.3 `family_expense_query`

```json
{
  "name": "family_expense_query",
  "description": "Query expenses with filtering, aggregation, and date ranges.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "start_date": {"type": "string", "format": "date"},
      "end_date": {"type": "string", "format": "date"},
      "category": {"type": "string", "enum": ["water", "gas", "electricity", "rent", "food", "transport", "hobbies", "medical", "utilitaries", "savings", "investments", "insurance", "other"]},
      "member_id": {"type": "string"},
      "aggregate": {
        "type": "string",
        "enum": ["none", "by_category", "by_month", "by_member"],
        "default": "none"
      },
      "limit": {"type": "integer", "default": 50}
    }
  }
}
```

### 4.4 `family_health_record`

```json
{
  "name": "family_health_record",
  "description": "Record or update a health metric for a family member.",
  "inputSchema": {
    "type": "object",
    "required": ["member_id", "metric", "value"],
    "properties": {
      "member_id": {"type": "string"},
      "metric": {
        "type": "string",
        "enum": ["weight", "height", "bmi", "sleep_hours", "sleep_quality", "activity_minutes", "activity_type", "water_intake", "blood_pressure_systolic", "blood_pressure_diastolic", "heart_rate", "sickness", "mood", "note"]
      },
      "value": {
        "type": ["number", "string"],
        "description": "Metric value (numeric for measurements, text for notes/sickness)"
      },
      "date": {"type": "string", "format": "date", "default": "today"},
      "note": {"type": "string", "description": "Additional context"}
    }
  }
}
```

### 4.5 `family_health_query`

```json
{
  "name": "family_health_query",
  "description": "Query health metrics with trends, comparisons, and alerts.",
  "inputSchema": {
    "type": "object",
    "required": ["member_id"],
    "properties": {
      "member_id": {"type": "string"},
      "metric": {"type": "string", "enum": ["weight", "bmi", "sleep_hours", "activity_minutes", "water_intake", "all"]},
      "start_date": {"type": "string", "format": "date"},
      "end_date": {"type": "string", "format": "date"},
      "include_trend": {"type": "boolean", "default": true, "description": "Calculate trend direction"},
      "include_alerts": {"type": "boolean", "default": false, "description": "Flag concerning values"}
    }
  }
}
```

### 4.6 `family_diet_get`

```json
{
  "name": "family_diet_get",
  "description": "Get the current family diet configuration and nutritional analysis.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "member_id": {"type": "string", "description": "Get personalized diet for a specific member (includes age/weight adjustments)"},
      "include_analysis": {"type": "boolean", "default": true, "description": "Include nutritional benefit/risk analysis"}
    }
  }
}
```

### 4.7 `family_diet_suggest`

```json
{
  "name": "family_diet_suggest",
  "description": "Propose a dietary change. Requires member confirmation to take effect.",
  "inputSchema": {
    "type": "object",
    "required": ["change"],
    "properties": {
      "change": {
        "type": "object",
        "description": "Proposed dietary change details",
        "properties": {
          "category": {"type": "string", "enum": ["vegetables", "lacteal", "meat", "fish", "fruits", "carbohydrates", "extras"]},
          "action": {"type": "string", "enum": ["increase", "decrease", "remove", "add"]},
          "item": {"type": "string", "description": "Specific food item"},
          "reason": {"type": "string", "description": "Why this change is recommended"}
        }
      },
      "member_id": {"type": "string", "description": "Target a specific member (empty = family-wide)"}
    }
  }
}
```

### 4.8 `family_objective_track`

```json
{
  "name": "family_objective_track",
  "description": "Track progress on a family member's life objective. Creates schedule items and learning plans.",
  "inputSchema": {
    "type": "object",
    "required": ["member_id", "objective_id", "progress"],
    "properties": {
      "member_id": {"type": "string"},
      "objective_id": {"type": "string"},
      "progress": {
        "type": "object",
        "properties": {
          "status": {"type": "string", "enum": ["not_started", "in_progress", "stuck", "completed", "paused"]},
          "completion_pct": {"type": "integer", "minimum": 0, "maximum": 100},
          "note": {"type": "string"}
        }
      },
      "update_schedule": {
        "type": "boolean",
        "default": false,
        "description": "Regenerate daily schedule based on progress"
      }
    }
  }
}
```

---

## 5. Skill Tools

### 5.1 `skill_list`

```json
{
  "name": "skill_list",
  "description": "List all available skills that Methode has acquired.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "domain": {
        "type": "string",
        "enum": ["economy", "medical", "diet", "objectives", "education", "communication", "system"],
        "description": "Filter by domain"
      },
      "include_inactive": {
        "type": "boolean",
        "default": false,
        "description": "Include soft-disabled skills"
      }
    }
  }
}
```

### 5.2 `skill_load`

```json
{
  "name": "skill_load",
  "description": "Load a skill's full definition, including instructions, tools, and reference data.",
  "inputSchema": {
    "type": "object",
    "required": ["skill_id"],
    "properties": {
      "skill_id": {"type": "string", "description": "Skill identifier"},
      "depth": {
        "type": "string",
        "enum": ["instructions", "full", "with_examples"],
        "default": "full",
        "description": "How much detail to load (progressive disclosure)"
      }
    }
  }
}
```

### 5.3 `skill_create`

```json
{
  "name": "skill_create",
  "description": "Create a new skill definition from a complex task workflow. Auto-discovers patterns and saves as reusable skill.",
  "inputSchema": {
    "type": "object",
    "required": ["name", "description"],
    "properties": {
      "name": {"type": "string", "description": "Skill name (kebab-case)"},
      "description": {"type": "string", "description": "What this skill does"},
      "domain": {"type": "string", "enum": ["economy", "medical", "diet", "objectives", "education", "communication", "system"]},
      "workflow": {
        "type": "array",
        "items": {"type": "string"},
        "description": "Step-by-step workflow this skill automates"
      },
      "prompt_template": {
        "type": "string",
        "description": "System prompt additions for this skill"
      },
      "tool_dependencies": {
        "type": "array",
        "items": {"type": "string"},
        "description": "Tool names this skill depends on"
      }
    }
  }
}
```

---

## 6. Voice Tools

### 6.1 `voice_speak`

```json
{
  "name": "voice_speak",
  "description": "Send a voice message to a family member via Minimax Text-to-Speech API.",
  "inputSchema": {
    "type": "object",
    "required": ["member_id", "text"],
    "properties": {
      "member_id": {"type": "string", "description": "Target family member"},
      "text": {"type": "string", "description": "Text to speak"},
      "voice_id": {
        "type": "string",
        "description": "Voice profile (defaults to member's preferred voice)"
      },
      "emotion": {
        "type": "string",
        "enum": ["neutral", "cheerful", "encouraging", "serious", "warm"],
        "default": "neutral"
      },
      "urgency": {
        "type": "string",
        "enum": ["normal", "important", "urgent"],
        "default": "normal"
      }
    }
  }
}
```

---

## 7. System Tools

### 7.1 `system_think`

```json
{
  "name": "system_think",
  "description": "Internal scratchpad for chain-of-thought reasoning, planning, and self-reflection. Not visible to users.",
  "inputSchema": {
    "type": "object",
    "required": ["thought"],
    "properties": {
      "thought": {"type": "string", "description": "Your current reasoning, plan, or analysis"},
      "mode": {
        "type": "string",
        "enum": ["reason", "plan", "reflect", "decompose"],
        "default": "reason",
        "description": "Thinking mode: reason=analyze, plan=decompose steps, reflect=review past actions"
      }
    }
  }
}
```

### 7.2 `system_confirm`

```json
{
  "name": "system_confirm",
  "description": "Request human confirmation before executing a potentially impactful action.",
  "inputSchema": {
    "type": "object",
    "required": ["action", "reason"],
    "properties": {
      "action": {"type": "string", "description": "What you intend to do"},
      "reason": {"type": "string", "description": "Why this action needs confirmation"},
      "impact": {
        "type": "string",
        "enum": ["low", "medium", "high"],
        "default": "medium",
        "description": "Potential impact level"
      },
      "proposed_outcome": {
        "type": "string",
        "description": "What will happen if confirmed"
      }
    }
  }
}
```

### 7.3 `system_time`

```json
{
  "name": "system_time",
  "description": "Get the current date, time, and timezone for scheduling and temporal reasoning.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "timezone": {
        "type": "string",
        "default": "UTC",
        "description": "IANA timezone (e.g., 'America/Sao_Paulo', 'Europe/Lisbon')"
      }
    }
  }
}
```

---

## Tool Organization in Agent Core

### Tool Categories by Access Level

| Level | Category | Access |
|-------|----------|--------|
| Always | System tools (think, time) | Implicit — always available |
| Session | Memory tools, Family data tools | Available after member auth |
| Request | Web tools, Browser tools, Voice tools | On-demand by agent reasoning |
| Progressive | Skill tools | Discovered when needed |

### MCP Server Mapping

Each tool category maps to an MCP server (some may be combined):

```
MCP Servers:
├── system-server    → system_think, system_confirm, system_time
├── web-server       → web_search, web_extract, web_scrape
├── browser-server   → browser_navigate..browser_execute_js (sidecar)
├── memory-server    → memory_store..memory_forget
├── family-server    → family_member_get..family_objective_track
├── skill-server     → skill_list, skill_load, skill_create
└── voice-server     → voice_speak
```

### Rust Types (rmcp)

Each tool maps to a Rust struct implementing `rmcp::Tool`:

```rust
#[derive(Serialize, Deserialize, JsonSchema)]
struct WebSearchInput {
    query: String,
    topic: Option<Topic>,
    depth: Option<SearchDepth>,
    max_results: Option<u8>,
    include_answer: Option<bool>,
}

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str { "web_search" }
    fn description(&self) -> &str { "Search the web..." }
    fn input_schema(&self) -> Value { serde_json::to_value(WebSearchInput::schema()).unwrap() }

    async fn call(&self, args: Value) -> Result<ToolResult, ToolError> {
        let input: WebSearchInput = serde_json::from_value(args)?;
        // → reqwest to Tavily/Exa → return results
    }
}
```
