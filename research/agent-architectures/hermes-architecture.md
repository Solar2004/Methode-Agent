# Hermes Agent Architecture Research

**Source**: https://github.com/NousResearch/Hermes-Function-Calling | NousResearch ecosystem

## Overview

Hermes Agent is a self-improving autonomous AI agent built by NousResearch. It's a comprehensive system with CLI, messaging gateway (20 platforms), and IDE integration — all converging on a single `AIAgent` class.

## Core Architecture

### Reasoning Loop

```
User input → Prompt Builder (10 cached layers) → Provider Runtime → API Call → Tool Dispatch (Registry) → Results → Response → SQLite Persist
```

- Single `AIAgent` class (~13,700 lines in `run_agent.py`)
- Three entry points: CLI, Messaging Gateway, ACP (IDE)
- Three API modes: `chat_completions`, `codex_responses`, `anthropic_messages` — all converge on OpenAI-style internal format
- All conversations persisted to SQLite

### Skill System (Key Innovation)

**Progressive Disclosure** (3 levels to minimize tokens):

| Level | What | Token Cost |
|-------|------|------------|
| 0 | Skills index in system prompt (name + description only) | ~3k tokens |
| 1 | Agent calls `skill_view(name)` to load full SKILL.md | On-demand |
| 2 | Agent loads specific reference files | On-demand |

**SKILL.md format**: YAML frontmatter (name, description, version, platforms, conditional activation) + markdown body (when to use, procedure, pitfalls, verification).

**Auto-creation**: After complex tasks (5+ tool calls), agent auto-creates skills via `skill_manage` tool. This is its **procedural memory**.

**Self-evolution**: Separate repo `hermes-agent-self-evolution` uses DSPy + GEPA (Genetic-Pareto Prompt Evolution) to automatically mutate and optimize skill files, tool descriptions, and system prompts.

### Tool System

- 61 tools across 52 toolsets, self-registering at import time via `registry.register()`
- Execution: Single tools run in main thread, parallel tools via `ThreadPoolExecutor`
- Interactive tools force sequential execution
- Results reordered to match original call order
- 7 terminal backends: local, Docker, SSH, Singularity, Modal, Daytona, Vercel Sandbox

### Function Calling Format (Hermes-Function-Calling)

ChatML format with `<tools>` XML tags for signatures, `<tool_call>`/`<tool_response>` XML wrapping.

Hermes 3 adds GOAP (Goal-Oriented Action Planning) with `<scratch_pad>`:
```
Goal: <restate user request>
Actions: <python-style function calls>
Observation: <tool results summarized>
Reflection: <evaluate query-tool relevance, analyze task status>
```

### Memory System

Two-tier:
1. **Bounded persistent** (~1,300 tokens): MEMORY.md (2,200 chars) + USER.md (1,375 chars). Frozen snapshot at session start. Agent manages via `memory` tool (add/replace/remove).
2. **Session search** (unlimited): SQLite with FTS5. `session_search` tool queries past sessions with LLM summarization.

8 external memory providers as plugins (Honcho, OpenViking, Mem0, etc.).

## Key Design Principles

- **Prompt stability**: System prompt doesn't change mid-session (preserves caching)
- **Observable execution**: Tool calls visible via callback surfaces
- **Interruptible**: API calls and tool execution cancellable mid-flight
- **Platform-agnostic**: One AIAgent serves all entry points
- **Loose coupling**: Optional subsystems use registry patterns
- **Profile isolation**: Each profile gets its own config, memory, and sessions

## Pros for Methode-Agent

- **Skill system is excellent**: Progressive disclosure is the right pattern. Auto-creation from complex tasks is powerful.
- **Self-evolution**: DSPy/GEPA for optimizing prompts is interesting for a long-running family agent.
- **Memory system**: Bounded + searchable is a good two-tier approach. Engram already follows similar patterns.
- **Function calling format**: GOAP scratch_pad reasoning is worth adopting.
- **12-factor profile isolation**: Each family member could have an isolated profile.

## Cons for Methode-Agent

- Single monolith class (13,700 lines) — hard to maintain, hard to test
- Memory is too limited (2,200 chars) for a family agent that needs to know months of context
- No proactive behavior — purely reactive
- No voice integration
- Python-based — we need Rust
- Feature surface is enormous (complexity)
