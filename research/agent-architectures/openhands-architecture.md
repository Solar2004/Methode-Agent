# OpenHands Architecture Research

**Source**: https://docs.openhands.dev/sdk | https://github.com/OpenHands/OpenHands

## Overview

OpenHands is an AI-driven development platform centered around a **Software Agent SDK** that provides a type-safe framework for building and deploying coding agents. Now at 72.6k stars, it's the leading open-source coding agent framework.

## Core Architecture

### Four-Package System

| Package | Purpose |
|---------|---------|
| `openhands.sdk` | Core agent framework + base workspace classes |
| `openhands.tools` | Pre-built tools (bash, file editing, etc.) |
| `openhands.workspace` | Extended workspace implementations (Docker, remote) |
| `openhands.agent_server` | Multi-user FastAPI + WebSocket server |

### Key Components (SDK)

1. **Agent** — The reasoning-action loop. Calls LLM for decisions, executes tools, processes observations.
2. **Conversation** — Manages conversation state and lifecycle. Stateless, immutable.
3. **LLM** — Provider-agnostic interface with retry and telemetry. OpenAI-compatible.
4. **Tool System** — Action/Observation/Executor pattern. All tools follow typed base class definitions. MCP integration built-in.
5. **Events** — Typed event framework (action, observation, user messages, state updates).
6. **Workspace** — `LocalWorkspace` (same process) or `RemoteWorkspace` (Docker/remote).
7. **Skill** — Reusable user-defined prompts with trigger-based activation.
8. **Condenser** — Conversation history compression for token management.
9. **Security** — Action risk assessment and validation before execution.

### Execution Flow

```
User → Conversation → Agent → LLM (what to do?) → Tool (execute) → Observation → LLM (continue?) → Done
```

### Deployment Modes

- **Local**: Everything in one process, `LocalWorkspace`, no Docker needed.
- **Sandboxed**: Docker/Remote workspaces, `agent_server` auto-spawned in containers.
- Same agent code works in both modes — swap workspace type.

## Key Design Principles

- **Statelessness**: Immutable components, type-safe Pydantic models.
- **Composability**: Components swap independently (workspace, LLM provider, tools).
- **Security-first**: Action risk assessment before tool execution.
- **Provider-agnostic**: Works with any LLM (Claude, GPT, Qwen, etc.).

## Pros for Methode-Agent

- Strong reference for tool system design (Action/Observation pattern)
- MCP integration pattern is directly transferable to Rust
- Security model (action validation before execution) should be adopted
- Skill system (trigger-based activation) is clean

## Cons for Methode-Agent

- Python-based — we need Rust. Architecture patterns transfer, code does not.
- Coding-focused — our agent needs broader life domains (health, economy, diet)
- No built-in proactive behavior — designed for reactive task execution
- No voice integration
- No hierarchical memory system
