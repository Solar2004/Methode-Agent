# Methode-Agent — System Architecture

## 1. Overview

Methode is a 24/7 proactive AI agent for family life management. It runs as a single Rust binary serving a Next.js frontend, with an MCP-based tool architecture and SQLite persistence.

### Design Goals
- **Proactive**: Scheduler-driven check-ins, alerts, and suggestions (not just reactive)
- **Modular**: Skills, tools, and domain modules are swappable and extensible
- **Persistent**: All state survives restarts (SQLite + FTS5)
- **Secure**: Family auth (username+PIN), session cookies, action risk validation
- **Voice-native**: Minimax voice API for natural family interaction

---

## 2. Crate Layout (Rust Workspace)

```
methode/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── methode-core/             # Agent reasoning loop + scheduler
│   ├── methode-llm/              # LLM provider abstraction (wraps Rig)
│   ├── methode-tools/            # Tool registry + MCP integration
│   ├── methode-memory/           # Persistence layer (sqlx + SQLite)
│   ├── methode-skills/           # Skill system (progressive disclosure)
│   ├── methode-domain/           # Domain models (shared types)
│   ├── methode-api/              # HTTP API server (axum)
│   ├── methode-web/              # Web interaction (Tavily, Exa, browser)
│   └── methode-voice/            # Voice API (Minimax)
├── src/main.rs                   # Entry point, wires all crates
├── frontend/                     # Next.js 15 + Shadcn (poke)
├── tests/                        # Integration tests (lute)
└── docs/                         # Documentation
```

### Crate Dependency Flow

```
src/main.rs
    │
    ├── methode-api ─────────────────────────────────────┐
    │       │                                             │
    │       ▼                                             │
    ├── methode-core                                      │
    │       │                                             │
    │       ├── methode-llm                               │
    │       ├── methode-tools                             │
    │       │       └── methode-web                       │
    │       │       └── methode-voice                     │
    │       ├── methode-skills                            │
    │       └── methode-memory                            │
    │                                                     │
    └── methode-domain ◄──── ALL CRATES DEPEND ON THIS ──┘
```

**Rules:**
- `methode-domain` has ZERO dependencies (pure data types, no std? minimal deps)
- `methode-core` depends on all other `methode-*` crates (the hub)
- `methode-api` depends on `methode-core` and `methode-domain`
- No circular dependencies allowed
- All crates depend on `methode-domain`

---

## 3. Component Design

### 3.1 methode-domain (Shared Types)

Zero-dependency crate defining all shared data types.

```rust
// Family structure
struct Family { id, name, members: Vec<Member>, config: FamilyConfig }
struct Member { id, name, pin_hash, role: MemberRole, avatar, preferences }
enum MemberRole { Admin, Parent, Child, Teen }

// Economy
struct Expense { id, category, amount, date, member_id, recurring, note }
enum ExpenseCategory { Water, Gas, Electricity, Rent, Food, Transport, ... }
struct Budget { category, monthly_limit, current_spend, alert_threshold }

// Health
struct HealthRecord { member_id, date, weight, height, bmi, sleep_hours, ... }
struct DietConfig { member_id, restrictions, preferences, fasting_schedule }

// Objectives
struct Objective { id, member_id, title, category, target_date, progress }
struct DailySchedule { member_id, date, slots: Vec<TimeSlot> }

// Skills
struct Skill { id, name, description, version, trigger_phrases, body_path }

// Memory
struct Memory { id, key, content, created_at, accessed_at, importance }
struct Session { id, member_id, start_time, end_time, summary }
```

### 3.2 methode-core (Agent Engine)

The heart of the system. Two main loops:

#### Reasoning Loop (Reactive)
```
Input (message or event)
    → LLM (Rig) with system prompt + GOAP scratch_pad
    → Tool selection & execution via MCP
    → Observation processing
    → LLM continuation
    → Response
```

#### Scheduler Loop (Proactive)
```
Timer tick (every N minutes)
    → Check scheduled tasks
    → Check data thresholds (budget alerts, health gaps, etc.)
    → Generate proactive messages
    → Queue for delivery (voice/web)
```

**Key types:**
```rust
struct Agent {
    llm: LlmProvider,
    tools: ToolRegistry,
    memory: MemoryStore,
    skills: SkillManager,
    scheduler: Scheduler,
}

struct Scheduler {
    tasks: Vec<ScheduledTask>,
    interval: Duration,
    check_fn: fn() -> Vec<ProactiveAction>,
}
```

### 3.3 methode-llm (LLM Provider)

Wraps Rig to provide:
- Provider-agnostic interface (Claude, GPT, Gemini, local)
- System prompt assembly (base + skills index + memory context)
- GOAP scratch_pad injection
- Retry, timeout, telemetry

```rust
struct LlmProvider {
    client: rig::providers::Provider,
    system_prompt_builder: SystemPrompt,
}

impl LlmProvider {
    async fn reason(&self, input: &str, context: &Context) -> Result<AgentDecision>;
    async fn structured_output<T: Deserialize>(&self, prompt: &str) -> Result<T>;
}
```

### 3.4 methode-tools (Tool Registry)

MCP-compliant tool system via rmcp.

```rust
struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
    mcp_server: McpServer,
}

#[async_trait]
trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> serde_json::Value;  // JSON Schema
    async fn execute(&self, params: serde_json::Value) -> Result<ToolResult>;
}

// MCP content format for direct rmcp compliance
struct ToolResult {
    content: Vec<ContentBlock>,
    is_error: bool,
}

enum ContentBlock {
    Text { text: String },
    Resource { resource: ResourceContent },
    // Extensible per MCP spec
}
```

**Built-in tools:**

| Tool | Provider | Description |
|------|----------|-------------|
| `web_search` | methode-web | Tavily + Exa search |
| `web_scrape` | methode-web | Direct URL scraping |
| `browser_navigate` | methode-web | Playwright: navigate to URL |
| `browser_click` | methode-web | Playwright: click element by selector |
| `browser_type` | methode-web | Playwright: type text into element |
| `browser_extract` | methode-web | Playwright: extract text from element |
| `browser_screenshot` | methode-web | Playwright: take page screenshot |
| `memory_store` | methode-memory | Save to persistent memory |
| `memory_search` | methode-memory | FTS5 search across memories |
| `skill_load` | methode-skills | Load full skill details |
| `skill_create` | methode-skills | Auto-create skill from task |
| `voice_speak` | methode-voice | Send voice message via Minimax |
| `expense_create` | methode-domain | Record a new expense |
| `expense_query` | methode-domain | Query expenses by category/date/member |
| `health_log_metric` | methode-domain | Log a health metric for a member |
| `diet_get_config` | methode-domain | Get family diet configuration |
| `objective_create` | methode-domain | Create a new objective for a member |
| `objective_update` | methode-domain | Update objective progress or status |

### 3.5 methode-memory (Persistence)

SQLite-backed memory with FTS5 full-text search.

```rust
struct MemoryStore {
    db: sqlx::SqlitePool,
}

// Schema
struct MemoryTable {
    id: TEXT PRIMARY KEY,
    key: TEXT NOT NULL,           // unique identifier for upsert
    content: TEXT NOT NULL,       // structured "What/Why/Where/Learned"
    scope: TEXT NOT NULL,         // "family" | "member:<id>"
    importance: INTEGER,          // 0-10, for retrieval ranking
    created_at: TIMESTAMP,
    accessed_at: TIMESTAMP,
    revision: INTEGER DEFAULT 1,  // for topic upserts
}

// FTS5 virtual table for full-text search
CREATE VIRTUAL TABLE memory_fts USING fts5(content, key, content=memory);
```

**Dream cycle** (background consolidation):
```
Every N hours (configurable, e.g. 2am):
    1. Read recent episodic memories (last 24h)
    2. Summarize and condense
    3. Update member profiles with new observations
    4. Prune low-importance ephemeral data
    5. Save consolidated memories with new topic keys
```

### 3.6 methode-skills (Skill System)

Progressive disclosure skill system (Hermes pattern).

```rust
struct SkillManager {
    index: Vec<SkillIndex>,      // Level 0: always in prompt
    store: HashMap<String, Skill>, // Level 1-2: on demand
}

struct SkillIndex {
    name: String,
    description: String,         // ~2 lines, fits in system prompt
    version: u32,
}

struct Skill {
    index: SkillIndex,
    body: String,                // Full skill content (loaded on demand)
    references: Vec<String>,     // Paths to reference files (Level 2)
    trigger_phrases: Vec<String>, // Auto-suggest when these phrases appear
    created_by: SkillOrigin,     // "built-in" | "agent-created" | "installed"
}
```

**Skill discovery flow:**
```
1. System prompt includes skill index (~3k tokens)
2. Agent sees "economy.budget_analysis" in index
3. Agent calls `skill_load("economy.budget_analysis")`
4. SkillManager loads full body from SQLite
5. Agent follows skill instructions
6. After complex task (5+ tool calls), agent can call `skill_create()`
7. SkillManager stores new skill in SQLite
```

### 3.7 methode-api (HTTP Server)

Axum-based REST API serving the frontend and external integrations.

```rust
// Auth
POST   /api/v1/auth/login          { username, pin }  → { session_token, member }
POST   /api/v1/auth/logout         { session_token }  → ok
GET    /api/v1/auth/session        → { member: MemberProfile }
GET    /api/v1/auth/members        → { members: [{ id, name, role }] }

// Family Members
GET    /api/v1/members             → { members: MemberProfile[] }
GET    /api/v1/members/:id         → { member: MemberProfile }
PUT    /api/v1/members/:id         { name?, role?, pin?, avatar_url? } → { member }

// Economy
GET    /api/v1/economy/expenses    → { expenses: Expense[] }  (?category, ?from, ?to, ?page)
POST   /api/v1/economy/expenses    { expense }               → { expense }
PUT    /api/v1/economy/expenses/:id { updates }               → { expense }
DELETE /api/v1/economy/expenses/:id → 204
GET    /api/v1/economy/summary     → { total, by_category, by_member, savings_rate, suggestions }
POST   /api/v1/economy/scan-bill   { image (multipart) }     → { parsed }

// Medical
GET    /api/v1/medical/members/:id/metrics  → { metrics: HealthMetric[] }  (?metric, ?from, ?to)
POST   /api/v1/medical/members/:id/metrics  { record }                     → { metric }
GET    /api/v1/medical/members/:id/sickness → { reports: SicknessReport[] }
POST   /api/v1/medical/members/:id/sickness { symptom, severity, notes }   → { report }
GET    /api/v1/medical/members/:id/current  → { weight, bmi, sleep, activity, water, trends }

// Food / Diet
GET    /api/v1/diet/config         → { diet: DietConfig }
PUT    /api/v1/diet/config         { config }              → { diet }
GET    /api/v1/diet/analysis       → { benefits, risks, deficiencies, breakdown }
POST   /api/v1/diet/member/:id/override { restrictions, preferences } → { override }

// Objectives
GET    /api/v1/objectives          → { objectives: Objective[] }  (?member_id, ?status)
POST   /api/v1/objectives          { objective }                  → { objective }
PUT    /api/v1/objectives/:id      { updates }                    → { objective }
DELETE /api/v1/objectives/:id      → 204
GET    /api/v1/objectives/:id/schedule → { daily_tasks, weekly_plan, next_milestone }

// Study
GET    /api/v1/study               → { plans: StudyPlan[] }
POST   /api/v1/study/plan          { plan }              → { plan }
GET    /api/v1/study/plan/:id/lessons → { lessons: Lesson[] }

// Agent Interaction (granular domain-specific)
POST   /api/v1/agent/medical/checkin    { member_id, message, suggestions? } → ok
POST   /api/v1/agent/diet/suggestion    { suggestion }                       → { needs_confirmation, applied }
POST   /api/v1/agent/objectives/checkin { member_id, objective_id, progress_update } → ok
POST   /api/v1/agent/study/deliver      { member_id, lesson_id, voice_message_url?, content } → ok
GET    /api/v1/agent/status             → { online, last_active, current_task }

// Notifications (for proactive agent → frontend delivery)
GET    /api/v1/notifications       → { notifications: Notification[] }
POST   /api/v1/notifications/:id/read → 200

// Skill Management (admin-only)
POST   /api/v1/agent/skill/create  { skill_data } → { skill }
```

**Live updates** (v2 optional):
```
WebSocket /api/v1/ws
Events: "checkin" | "update" | "notification" | "suggestion"
For v1: use polling via GET /api/v1/notifications (30s interval)
```

### 3.8 methode-web (Web Access)

```rust
struct WebSearch {
    tavily: TavilyClient,        // reqwest-based
    exa: ExaClient,              // reqwest-based
}

struct BrowserControl {
    mcp_client: McpClient,       // Connects to Playwright MCP sidecar
}

impl WebSearch {
    async fn search(&self, query: &str) -> Result<Vec<SearchResult>>;
    async fn research(&self, query: &str) -> Result<ResearchReport>;  // Exa deep
}

impl BrowserControl {
    async fn navigate(&self, url: &str) -> Result<PageState>;
    async fn click(&self, selector: &str) -> Result<PageState>;
    async fn extract(&self, selector: &str) -> Result<String>;
    async fn screenshot(&self) -> Result<Vec<u8>>;
}
```

### 3.9 methode-voice (Voice)

```rust
struct VoiceClient {
    minimax: MinimaxApi,         // reqwest → api.minimax.com
}

impl VoiceClient {
    async fn voice_speak(&self, member_id: &str, text: &str) -> Result<()>;
    async fn text_to_speech(&self, text: &str, voice_id: &str) -> Result<Vec<u8>>;
    // TODO: speech-to-text for family member voice input
}
```

---

## 4. Data Flow

### 4.1 Family Member Chat (Reactive)

```
Browser/Phone
    → POST /api/v1/agent/medical/checkin (or diet/suggestion, objectives/checkin, study/deliver)
    → methode-api validates session
    → methode-core::Agent::process(message)
        → Load system prompt + GOAP scratch_pad
        → Load active skills index
        → Load relevant memories (FTS5)
        → LLM call (Rig → Claude/GPT)
        → Parse tool calls
        → Execute via ToolRegistry
        → LLM continuation (or done)
        → Save to memory
    → AgentResponse { reply, actions }
    → methode-api returns JSON
    → Frontend renders reply
```

### 4.2 Proactive Check-in (Scheduler)

```
Scheduler tick
    → Check next scheduled task
    → methode-core::Agent::proactive_check(context)
        → LLM generates check-in message based on task type
        → If voice: methode-voice::voice_speak(member, message)
        → If web: enqueue notification for frontend
        → Log in memory
    → Continue to next tick
```

### 4.3 Dream Cycle (Background)

```
Cron trigger (off-peak hours)
    → methode-core::Consolidator::run()
        → Query recent episodic memories
        → Query member profiles
        → LLM: summarize new observations
        → LLM: detect patterns ("child asks about dinosaurs = new interest")
        → LLM: update profiles ("member.weight.trend = down 2kg this month")
        → Save consolidated memories (topic upsert)
        → Prune low-importance ephemeral data
    → Log completion
```

---

## 5. System Prompt Architecture

The system prompt is assembled dynamically from parts:

```
[FIXED BASE]           — Role definition, capabilities, rules (~500 tokens)
[GOAP FRAMEWORK]       — Goal/Actions/Observation/Reflection format (~200 tokens)
[SKILLS INDEX]         — Available skills + tool index: name + description (~4k tokens max)
[MEMORY CONTEXT]       — Relevant memories from FTS5 search (~2k tokens max)
[MEMBER PROFILES]      — Current family member data (~1k tokens)
[CURRENT STATE]        — Time, date, recent events, pending tasks (~500 tokens)
```

**Total target**: ~7k tokens (leaves ~93k for conversation in a 100k context window).

---

## 6. Security Model

### Authentication
- Username + PIN login → session cookie (signed, expiring)
- PIN stored as bcrypt hash (or argon2) in SQLite
- Session tokens: uuid v4, stored server-side

### Authorization
- Global data (expenses, economy) → admin members
- Personal data (health, objectives) → self + admin
- Family config changes → admin only

### Tool Safety
- Action risk assessment before tool execution (OpenHands pattern)
- Rate limiting on Tavily/Exa (cost control)
- Browser actions sandboxed in Docker container
- Voice API calls logged with member attribution

---

## 7. Error Handling Strategy

```rust
// Unified error type across all crates
enum AgentError {
    LlmError(String),
    ToolError { tool: String, message: String },
    AuthError(String),
    ValidationError(String),
    NotFound(String),
    Internal(String),
}
```

- All API endpoints return `Result<T, AgentError>` → axum error handler → JSON error response
- Agent reasoning loop: on LLM error → retry (max 3) → graceful degradation ("I'm having trouble thinking...")
- Tool execution: on failure → return `ToolResult { content: [error_block], is_error: true }` → agent decides next step
- Memory writes: fallible but non-fatal — agent continues without persistence if DB is down

---

## 8. Configuration

```toml
# methode/config.toml
[server]
host = "0.0.0.0"
port = 8080

[database]
path = "data/methode.db"

[llm]
provider = "anthropic"  # | openai | gemini
model = "claude-sonnet-4-20250514"
api_key = "${LLM_API_KEY}"

[tavily]
api_key = "${TAVILY_API_KEY}"

[exa]
api_key = "${EXA_API_KEY}"

[minimax]
group_id = "${MINIMAX_GROUP_ID}"
api_key = "${MINIMAX_API_KEY}"

[scheduler]
check_interval_secs = 300
dream_cycle_hour = 2  # 2am

[auth]
session_ttl_hours = 24
pin_cost = 12  # bcrypt rounds
```

---

## 9. Directory Mapping

| Existing Dir | Maps To | Purpose |
|---|---|---|
| `src/core/` | `crates/methode-core/` | Agent engine, scheduler, consolidation |
| `src/api/` | `crates/methode-api/` | Axum HTTP server, routes, middleware |
| `src/data/` | `crates/methode-memory/` + `crates/methode-domain/` | Data models + persistence |
| `src/cli/` | `crates/methode-tools/` (+ lute's testing) | Tool registry, MCP server |
| `src/ui/` | `frontend/` | Next.js 15 + Shadcn |
| `tests/` | `tests/` | Integration + unit tests |
