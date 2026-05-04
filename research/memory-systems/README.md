# Memory Systems Research — Methode Agent

## Overview

Research conducted by **hiro (Data & Business Logic Lead)** on memory systems suitable for a custom Rust-based AI agent with 24/7 proactive family management capabilities.

## Candidates Evaluated

### 1. Mem0 (mem0ai) — ⭐ STRONG CANDIDATE

- **Stars**: 54.8k | **License**: Apache 2.0 | **Stack**: Python (primary) + TypeScript
- **GitHub**: https://github.com/mem0ai/mem0
- **Paper**: arXiv 2504.19413 — "Building Production-Ready AI Agents with Scalable Long-Term Memory"

**Architecture**:
- Multi-level memory: User, Session, Agent
- New algorithm (Apr 2026): Single-pass ADD-only extraction
- Entity linking across memories for retrieval boosting
- Multi-signal retrieval: semantic (embedding) + BM25 keyword + entity matching fused in parallel

**Key Features**:
- Server mode with Docker compose (self-hosted)
- Dashboard UI for memory management
- API keys and auth built-in
- CLI tool for terminal memory management
- Plugin system (OpenClaw, Cursor, Claude plugins available)
- Skills directory with modular skill packaging

**Benchmarks**:
| Benchmark | Score | Notes |
|-----------|-------|-------|
| LoCoMo | 91.6 | +20 pts over previous algorithm |
| LongMemEval | 93.4 | +26 pts, +53.6 on assistant recall |
| BEAM (1M) | 64.1 | Production-scale at 1M tokens |
| BEAM (10M) | 48.6 | At 10M tokens |

**Verdict**: Excellent memory system. BUT — it's Python-primary, not Rust. Could be used as a sidecar service via its HTTP API. Best for: hybrid Rust-agent + Python memory server.

---

### 2. Letta (formerly MemGPT) — ⭐ STRONG CANDIDATE

- **Stars**: 22.4k | **License**: Apache 2.0 | **Stack**: Python
- **GitHub**: https://github.com/letta-ai/letta
- **Docs**: https://docs.letta.com/

**Architecture**:
- Memory blocks: `human` (user info) and `persona` (agent identity)
- Tools integration for agent actions
- Self-improving memory (agents can learn and remember over time)
- Skills and subagents support for modular behavior

**Key Features**:
- CLI tool (`letta`) for local agents
- HTTP API for integration (Python + TypeScript SDKs)
- Docker compose deployment
- Model-agnostic (recommends Opus 4.5, GPT-5.2)
- Agent memory blocks for structured context
- Subagent handoff for multi-agent orchestration

**Verdict**: Strong memory system but Python-focused. Like Mem0, usable as a sidecar. Its memory block concept (human/persona) is a useful design pattern we could adopt in Rust.

---

### 3. Engram — ⭐ IN-USE / REFERENCE

- **Status**: Already integrated into our hcom tooling (this agent uses it)
- **Focus**: Persistent memory for coding agents
- **Features**: FTS5 full-text search, topic key evolution, conflict detection, session tracking
- **Pattern**: SQLite-based with structured observation format

**Key Design Patterns** (borrow for Methode):
- Topic-keyed memory upserts (evolve a single observation over time)
- Structured content format (What/Why/Where/Learned)
- Conflict detection with human-in-the-loop judgment
- Session-based context recovery
- FTS5 for fast retrieval

**Verdict**: Good reference for SQLite-backed memory. The structured format and session tracking patterns are directly applicable.

---

### 4. BeeAI Framework (IBM) — REFERENCE PATTERNS

- **Stars**: 3.2k | **License**: Apache 2.0 | **Stack**: Python + TypeScript
- **GitHub**: https://github.com/i-am-bee/beeai-framework

**Relevant Patterns**:
- Memory module with built-in conversation history strategies
- Serialization for agent state persistence
- Multi-agent handoff patterns
- Tool-based skill system
- Middleware (trajectory logging, observability)

**Verdict**: Not a memory system per se, but its stateful agent architecture patterns are worth studying.

---

### 5. Memary / Zep / LangMem — NOT FULLY EVALUATED

- **Memary**: No public repository found (404). May have been renamed or made private.
- **Zep**: Open-source memory server for AI agents. Worth investigating further for Rust integration.
- **LangMem (LangChain)**: Python-based, tightly coupled to LangChain ecosystem.

## Recommendation for Methode Agent

### Architecture: Hybrid Approach

```
┌─────────────────────────────────────┐
│  Methode Agent (Rust)               │
│  ┌──────────────────────────────┐   │
│  │ Episodic Memory (in-process) │   │
│  │ • Current session context    │   │
│  │ • Recent conversation window │   │
│  │ • Working state              │   │
│  └──────────┬───────────────────┘   │
│             │                        │
│  ┌──────────▼───────────────────┐   │
│  │ Long-term Memory (sidecar)   │   │
│  │ • Mem0 server (Docker)       │   │
│  │   via HTTP API               │   │
│  │ • SQLite for structured data │   │
│  │ • Multi-signal retrieval     │   │
│  └──────────────────────────────┘   │
└─────────────────────────────────────┘
```

### Design Patterns to Implement in Rust:

1. **Memory Blocks** (from Letta): Structured `human` and `persona` blocks for agent identity + user context
2. **Topic-keyed Upserts** (from Engram): Memories evolve via stable topic keys
3. **Multi-signal Retrieval** (from Mem0): Combine semantic search + keyword + entity matching
4. **Session Context** (from Engram): Track sessions for context recovery
5. **Hierarchical Memory** (required by spec): Short-term (in-process) + long-term (persisted) + episodic (timeline)

### Open Questions:
- Should Mem0 be embedded as a Rust library or run as a sidecar HTTP service?
- What embedding model for semantic search? (Qwen 600M recommended by Mem0)
- Need to evaluate SQLite vs PostgreSQL for structured memory storage
- Conflict resolution strategy for overlapping/contradictory memories
