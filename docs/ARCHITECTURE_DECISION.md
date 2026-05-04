# Methode-Agent — Architecture Decision

## Converged from Research

### Tech Stack

| Layer | Choice | Source |
|-------|--------|--------|
| Language | **Rust** | Project brief |
| LLM Framework | **Rig** (0xPlaygrounds/rig) | judo — agent architectures + rust-frameworks |
| Tool Protocol | **MCP via rmcp** (rust-mcp/rmcp) | judo + lute |
| Web Search | **reqwest → Tavily + Exa** | lute |
| Browser Control | **MCP Browser Server** (Playwright sidecar) | lute |
| Database | **sqlx + SQLite** (FTS5) | judo + hiro |
| Web Framework | **axum** | judo |
| Frontend | **Next.js 15 + Shadcn** (static export) | poke |
| Auth | **Custom username + PIN** → Rust API → session cookie | poke |
| Voice | **reqwest → Minimax REST API** | (to be assigned) |
| Serialization | **serde + serde_json** | judo |

### Agent Architecture

```
Scheduler (cron/event loop)        ← PROACTIVE LAYER (unique to Methode)
    │
Agent Core (Reasoning Loop)
    ├── LLM Provider (Rig — Claude/GPT/etc.)
    ├── Planner (GOAP scratch_pad)
    ├── Tool Executor (Action→Observation pattern)
    │
Tool Registry (MCP-based via rmcp)
    ├── Web tools (Tavily, Exa, scrape)
    ├── Browser tools (Playwright MCP)
    ├── Memory tools (SQLite FTS5)
    ├── Voice tools (Minimax)
    └── Skill tools (progressive disclosure)
```

### Skill System — Progressive Disclosure (Hermes pattern)
- **Level 0**: Skill index in system prompt (name + description)
- **Level 1**: Load full skill on demand
- **Level 2**: Load reference files
- **Auto-creation**: After complex tasks, agent can create new skills
- **Domain modules**: economy, medical, diet, objectives, education as Rust modules

### Memory System — Hybrid
- **In-process**: Episodic (current session context, recent conversation)
- **Persistent**: SQLite + FTS5 (Engram-like pattern, implemented in Rust via sqlx)
- **Long-term**: Mem0 Docker sidecar (optional, for deep recall)
- **Dream cycle**: Periodic consolidation of short-term → long-term

### Action Model
All tools follow: typed **Action** → **Executor** runs it → typed **Observation** returned
MCP compliance ensures tool interoperability.

### Proactive Layer (Methode's Innovation)
- Scheduler loop for time-based triggers
- Daily check-ins, data analysis routines
- Proactive conversation initiation via voice/web
- Event-driven: data changes, time events, member activity

---

## Phase 2 Work Plan

1. **judo**: Write detailed architecture doc (docs/architecture.md) with module boundaries, dependency flow, component design
2. **hiro**: Design data models (family member, expenses, health metrics, diet, objectives, skills, memory)
3. **poke**: Design API contracts + frontend page structure
4. **lute**: Design tool interfaces (MCP schema definitions) + CI/testing strategy
5. **Orchestrator**: Review and greenlight each step, Minimax voice research
