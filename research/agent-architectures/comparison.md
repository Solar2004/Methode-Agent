# Agent Architecture Comparison & Synthesis

## Comparison Matrix

| Feature | OpenHands | Hermes | Recommended for Methode |
|---------|-----------|--------|------------------------|
| **Language** | Python | Python | **Rust** |
| **Architecture** | Modular packages | Monolith AIAgent | **Modular (like OpenHands)** |
| **Tool System** | Action/Observation/Executor | Registry + ThreadPool | **Action/Observation pattern** |
| **Skills** | Trigger-based activation | Progressive disclosure + auto-creation | **Progressive disclosure + auto-creation** |
| **Memory** | None built-in | SQLite FTS5 + bounded | **Engram + MemFS hierarchy + Dream cycle** |
| **Self-evolution** | None | DSPy/GEPA (early) | **Pattern to adopt later** |
| **MCP** | Built-in | Third-party | **Use rmcp Rust SDK** |
| **Proactive** | No | No | **Need to build** |
| **Security** | Action risk assessment | Container hardening | **Both patterns** |
| **Platforms** | Local + Docker + Remote | CLI + 20 gateways + IDE | **REST API + Website + Voice** |

## Key Patterns to Adopt for Methode

### 1. Action/Observation/Executor Tool Pattern (from OpenHands)
Every tool follows: typed Action → Executor runs it → typed Observation returned. Clean, testable, secure. Implement as Rust traits.

### 2. Progressive Disclosure Skill System (from Hermes)
Level 0: Index in system prompt. Level 1: Load on demand. Level 2: Load references. Auto-create skill after complex tasks. This is the right pattern for a family agent that evolves.

### 3. GOAP Reasoning Framework (from Hermes-3)
Scratch_pad with Goal → Actions → Observation → Reflection. Structured reasoning improves tool call accuracy.

### 4. Two-Tier Memory (from Hermes + Letta)
- Always-in-context: Critical family info (names, allergies, preferences, schedules)
- Searchable archive: All past conversations and observations via Engram FTS5
- Dream cycle: Periodic consolidation of short-term → long-term (from Letta)

### 5. Provider-Agnostic LLM Interface (from both)
Abstract behind a trait so we can swap Claude, GPT, Gemini, local models without changing agent logic.

### 6. Event-Based Execution (from OpenHands)
Typed event system for observability and debugging. Critical for a 24/7 agent.

## What Makes Methode Different

Both OpenHands and Hermes are **reactive** — they wait for user input. Methode must be **proactive**:

- Initiate conversations (e.g., "You haven't logged meals today")
- Check data and make suggestions (e.g., "Your grocery spending is up 15%")
- Run background tasks (e.g., research learning materials for objectives)
- Scheduled activities (e.g., daily health check-in at 8pm)

This requires an additional **Scheduler/Event Loop** layer not present in either architecture.

## Architecture Proposal (High-Level)

```
┌─────────────────────────────────────────────────────┐
│                   Scheduler (cron/event loop)         │
│  ─ triggers proactive actions, daily check-ins, etc. │
└──────────────────────┬──────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────┐
│                Reasoning Loop (Agent Core)            │
│  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │
│  │ Provider │─▶│ Planner  │─▶│ Tool Executor     │  │
│  │ (LLM)    │  │ (GOAP)   │  │ (Action→Result)   │  │
│  └──────────┘  └──────────┘  └──────────────────┘  │
└──────────────────────┬──────────────────────────────┘
                       │
        ┌──────────────┼──────────────┐
        ▼              ▼              ▼
┌──────────────┐ ┌──────────┐ ┌──────────────┐
│ Tool Registry │ │ Skills   │ │ Memory Layer  │
│ (MCP-based)   │ │ (Prog.   │ │ (Engram +     │
│               │ │ Disclos.)│ │  MemFS + Dream│
└──────────────┘ └──────────┘ └──────────────┘
```

## Tech Stack Recommendation

| Layer | Choice | Rationale |
|-------|--------|-----------|
| Language | Rust | Performance, safety, async, single binary |
| Runtime | Tokio | Industry standard async runtime |
| LLM Framework | Rig | Best Rust LLM abstraction, tool support |
| MCP | rmcp (Rust MCP SDK) | Standardized tool interface |
| HTTP | reqwest | Standard Rust HTTP client |
| DB | sqlx + SQLite | Async, compile-time checked queries |
| Serialization | serde + serde_json | Standard Rust serialization |
| Memory Backend | Engram (Go, via MCP) | Already proven, or reimplement pattern in Rust |
| Voice API | reqwest → Minimax REST | Simple REST, no SDK needed |
| Web Search | reqwest → Tavily/Exa REST | Simple REST, no SDK needed |
| Browser | MCP Browser Server (sidecar) | Playwright via MCP, not native Rust |
| Frontend | Shadcn (separate from Rust agent) | Rust serves API, frontend is JS/TS |
