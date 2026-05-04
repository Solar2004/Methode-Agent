# Architecture

Methode is a 24/7 proactive AI agent for family life management. It runs as a single Rust binary serving a Next.js frontend, with an MCP-based tool architecture and SQLite persistence.

## Tech Stack

| Layer | Choice |
|-------|--------|
| Language | **Rust** (edition 2024) |
| LLM Framework | **Rig** — provider-agnostic (Claude, GPT, Gemini, local) |
| Tool Protocol | **MCP** via rmcp |
| Web Framework | **Axum** 0.8 |
| Database | **SQLite** via sqlx with FTS5 full-text search |
| Frontend | **Next.js 15 + Shadcn** (static export) |
| Auth | Custom username + PIN (argon2 hashed) |
| Voice | Minimax TTS API |
| Web Search | Tavily + Exa |

## Crate Layout

The project is a Cargo workspace with 9 crates plus a binary entry point:

```
methode/                          # Workspace root
├── Cargo.toml                    # Workspace definition
├── crates/
│   ├── methode-domain/           # Shared types (zero deps) — used by ALL crates
│   ├── methode-core/             # Agent reasoning loop + scheduler + dream cycle
│   ├── methode-llm/              # LLM provider abstraction wrapping Rig
│   ├── methode-tools/            # MCP-compliant tool registry
│   ├── methode-memory/           # SQLite persistence with FTS5 search
│   ├── methode-skills/           # Progressive disclosure skill system
│   ├── methode-api/              # Axum HTTP server with all routes
│   ├── methode-web/              # Web interaction (Tavily, Exa, Playwright)
│   └── methode-voice/            # Minimax voice integration
├── src/main.rs                   # Entry point, wires all crates
├── migrations/                   # SQL migration files (001-010)
└── frontend/                     # Next.js 15 + Shadcn
```

### Crate Dependency Flow

```
main.rs
  ├── methode-api
  │     └── methode-core
  │           ├── methode-llm
  │           ├── methode-tools ← methode-web, methode-voice
  │           ├── methode-skills
  │           └── methode-memory
  └── methode-domain ◄── ALL crates depend on this
```

**Rules:**
- `methode-domain` has minimal dependencies (serde, chrono, uuid)
- `methode-core` is the hub — depends on all other crates
- No circular dependencies
- `methode-tools` defines Tool trait; domain crates implement it

## Agent Architecture

### Two Main Loops

**Reasoning Loop (Reactive):**
```
Input → LLM (Rig) with GOAP scratch_pad → Tool selection via MCP
      → Execute tool → Agent continuation → Response
```

**Scheduler Loop (Proactive — unique to Methode):**
```
Timer tick → Check scheduled tasks → Check data thresholds
           → Generate proactive messages → Queue for delivery
```

### GOAP Reasoning Framework

Every agent task uses Goal-Oriented Action Planning:
```
<scratch_pad>
Goal: <restate the task>
Actions: <function calls if needed>
Observation: <tool results summarized>
Reflection: <evaluate relevance, analyze status>
</scratch_pad>
```

### Skill System (Progressive Disclosure)

Skills are organized in 3 levels to minimize token usage:

| Level | What | Token Cost |
|-------|------|------------|
| 0 | Skill index in system prompt (name + description only) | ~4k |
| 1 | Full skill body loaded on demand | Variable |
| 2 | Reference files loaded when needed | Variable |

After complex tasks (5+ tool calls), the agent can auto-create new skills.

### Memory System

Two-tier with periodic consolidation:

- **Episodic**: Recent interactions, auto-expiring, importance-ranked
- **Long-term**: Topic-keyed persistent memories (Engram pattern)
- **Dream cycle**: Background process that consolidates episodic → long-term, prunes low-importance data

### Persistent Chat

Family members can have ongoing conversations with the agent, stored in SQLite with full history:

```
POST /api/v1/chat                  — Create conversation
GET  /api/v1/chat?member_id=...    — List conversations
GET  /api/v1/chat/:id              — Get conversation details
POST /api/v1/chat/:id/messages     — Send message + get AI reply
GET  /api/v1/chat/:id/messages     — Get message history
```

## System Prompt Architecture

The system prompt is assembled from 6 parts at session start:

```
[FIXED BASE]       — Role definition, capabilities, rules (~500 tokens)
[GOAP FRAMEWORK]   — Goal/Actions/Observation/Reflection format (~200 tokens)
[SKILLS INDEX]     — Available skills index (~4k tokens)
[MEMORY CONTEXT]   — Relevant FTS5 search results (~2k tokens)
[MEMBER PROFILES]  — Current family member data (~1k tokens)
[CURRENT STATE]    — Time, date, recent events (~500 tokens)
```

Total: ~8k tokens (leaves ~92k for conversation in a 100k context window).
