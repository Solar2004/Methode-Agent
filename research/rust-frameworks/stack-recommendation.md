# Rust AI Framework Research & Stack Recommendation

## Top Rust AI/LLM Frameworks

### 1. Rig (0xPlaygrounds/rig) ⭐ Top Pick
**GitHub**: https://github.com/0xPlaygrounds/rig

- **Purpose**: LLM-powered agent framework in Rust
- **Features**: Provider-agnostic (OpenAI, Cohere, Anthropic), tool/function calling, vector store integration, structured output extraction, agent abstraction
- **Strengths**: Well-designed Rust API, strong type safety, active development, good documentation
- **Weaknesses**: Relatively new ecosystem, smaller community than Python alternatives
- **Verdict**: Best foundation for building our agent. Provides agent abstraction + tool calling + provider abstraction out of the box.

### 2. llm-chain (arctic-hen7/llm-chain)
**GitHub**: https://github.com/arctic-hen7/llm-chain

- **Purpose**: Chains and pipelines for LLM calls
- **Features**: Prompt templates, step/chaining, tool usage, multiple provider support
- **Strengths**: Chain/pipeline pattern useful for multi-step tasks
- **Weaknesses**: Less active recently, fewer features than Rig
- **Verdict**: Overlap with Rig. Rig is more actively maintained.

### 3. Candle (HuggingFace/candle)
**GitHub**: https://github.com/huggingface/candle

- **Purpose**: ML framework in Rust (inference, not just LLM chat)
- **Features**: Run local models, GPU/CPU inference, no Python dependency
- **Strengths**: HuggingFace-backed, local model execution
- **Weaknesses**: Overkill if using cloud LLM APIs, inference-focused not agent-focused
- **Verdict**: Not for our primary use case. Skip unless we need local model inference.

### 4. rustformers/llama-rs
**GitHub**: https://github.com/rustformers/llama-rs

- **Purpose**: Llama model inference in Rust
- **Features**: Local LLM inference
- **Strengths**: Pure Rust, no Python deps
- **Weaknesses**: Single-purpose, less active
- **Verdict**: Skip — we'll use cloud LLM APIs via Rig.

## MCP Integration

### rmcp (Rust MCP SDK)
**GitHub**: https://github.com/rust-mcp/rmcp

- **Purpose**: Rust implementation of the Model Context Protocol
- **Features**: Client and server SDK, JSON-RPC 2.0, tool/ resource/prompt primitives
- **Status**: Active development, community tier
- **Verdict**: Use this to expose all tools as MCP resources. Makes our tool system interoperable with any MCP client.

## Core Rust Stack for Methode-Agent

| Crate | Purpose | Why |
|-------|---------|-----|
| **tokio** | Async runtime | Industry standard async runtime for Rust |
| **rig** | LLM agent framework | Provider-agnostic agent + tool calling + structured output |
| **rmcp** | MCP client/server | Standardized tool interface protocol |
| **reqwest** | HTTP client | Tavily, Exa, Minimax API calls |
| **sqlx** | Database | Async SQLite with compile-time checked queries |
| **serde + serde_json** | Serialization | Standard Rust JSON handling |
| **tracing** | Logging/observability | Structured logging for 24/7 operation |
| **clap** | CLI argument parsing | For CLI mode if needed |
| **axum** | Web framework | REST API server for frontend + voice integration |
| **chrono** | Date/time | Scheduling and time-based operations |
| **tower** | Middleware | Rate limiting, retry, auth middleware for API |

## Architecture Notes

### Why Rig + custom tool system vs. full framework

Rig provides the LLM abstraction layer (providers, completions, structured output) and a basic agent/tool pattern. We'll build our own:
- **Reasoning loop** on top of Rig's LLM client
- **Tool system** using rmcp for MCP compliance
- **Memory system** implementing Engram-like patterns in Rust
- **Scheduler** for proactive behavior (not in any existing Rust framework)

### Key Design Decisions

1. **Rig for LLM, not for agent**: Use Rig's provider abstraction and completion pipeline. Build custom agent loop on top.
2. **MCP as tool boundary**: All tools exposed via MCP (rmcp). This means:
   - Tools can be written in any language (Playwright Python sidecar, etc.)
   - Future-proof: any MCP client can use our tools
   - Clean separation: agent core doesn't need to know tool implementation details
3. **sqlx over diesel**: sqlx is async-native, compile-time checked, and simpler for our schema evolution needs.
4. **axum for API**: Modern, async, well-maintained. Serves REST endpoints for the frontend + voice callbacks.
5. **Engram patterns, not Engram binary**: We can implement the same SQLite + FTS5 pattern in Rust with sqlx rather than shelling out to the Go engram binary.

## Example Cargo.toml Dependencies

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
rig = "0.5"  # LLM framework
rmcp = "0.1" # MCP SDK
reqwest = { version = "0.12", features = ["json"] }
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1"
tracing-subscriber = "0.3"
axum = "0.7"
chrono = { version = "0.4", features = ["serde"] }
tower = "0.4"
clap = { version = "4", features = ["derive"] }
```

## Comparison: Rust vs Python for This Project

| Factor | Rust | Python |
|--------|------|--------|
| Performance | ✅ Excellent | ⚠️ Adequate |
| Memory safety | ✅ Built-in | ⚠️ GC-dependent |
| Binary size | ⚠️ Large (but single) | ❌ Requires runtime |
| Async | ✅ tokio is best-in-class | ⚠️ asyncio works |
| Agent ecosystem | ❌ Small (Rig, rmcp) | ✅ Huge (LangChain, etc.) |
| ML/AI libraries | ⚠️ Growing (candle, burn) | ✅ Massive |
| Development speed | ⚠️ Slower compile times | ✅ Fast iteration |
| Deployment | ✅ Single binary | ❌ Python + deps needed |
| Type safety | ✅ Excellent | ⚠️ Optional types |
| Safety-critical | ✅ Great | ⚠️ Error-prone |

**Verdict**: Rust is the right choice per project brief. The ecosystem has reached critical mass (Rig + rmcp + sqlx + axum). The compile-time safety is worth the slower iteration for a 24/7 production agent.
