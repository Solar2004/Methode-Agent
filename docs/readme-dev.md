# Development Guide

## Prerequisites

- **Rust** 1.85+ (edition 2024)
- **Node.js** 20+ and npm
- **SQLite** (included via sqlx)

## Quick Start

```bash
cp .env.example .env
# Edit .env with your API keys (see below)

# Start backend (Rust) + frontend (Next.js) simultaneously
make dev
```

The backend starts on `http://localhost:8080` and the frontend on `http://localhost:3000`. The frontend proxies `/api/v1/*` requests to the backend.

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | No | `sqlite::memory:` | SQLite path (`sqlite:data/methode.db` for persistence) |
| `HOST` | No | `0.0.0.0` | Server bind address |
| `PORT` | No | `8080` | Server port |
| `LLM_PROVIDER` | No | `openai` | `openai` or `anthropic` |
| `LLM_MODEL` | No | `gpt-4o` | Model name |
| `LLM_API_KEY` | Yes* | — | OpenAI-compatible API key |
| `LLM_BASE_URL` | No | `https://api.openai.com` | For local/Ollama/OpenCode Go API |
| `ANTHROPIC_API_KEY` | Yes* | — | Required if `LLM_PROVIDER=anthropic` |
| `TAVILY_API_KEY` | No | — | Web search (Tavily) |
| `EXA_API_KEY` | No | — | Deep research (Exa) |
| `MINIMAX_API_KEY` | No | — | Voice TTS (Minimax) |
| `BROWSER_MCP_URL` | No | — | Playwright MCP server URL |

\* Required for agent chat to produce AI responses. The server starts without it but `/api/v1/chat` will return fallback replies.

## Makefile Targets

| Target | Description |
|--------|-------------|
| `make lint` | Run clippy + rustfmt + prettier |
| `make test` | Run all Rust + frontend tests |
| `make build` | Release build of both stacks |
| `make check` | Fast validation (cargo check + tsc) |
| `make ci` | `lint` → `test` → `build` |
| `make dev` | Start backend + frontend for development |
| `make coverage` | Generate coverage reports |
| `make clean` | Clean build artifacts |

## Testing

### Rust Tests

```bash
# All workspace tests
cargo test --workspace

# Specific crate
cargo test -p methode-web

# Integration tests (chat API, etc.)
cargo test -p methode --tests

# With output
cargo test -- --nocapture
```

Tests use in-memory SQLite with migrations and seed data — no external database needed.

### Frontend Tests

```bash
cd frontend
npx vitest --run
```

### Pre-commit Hooks

```bash
pip install pre-commit  # or: brew install pre-commit
pre-commit install
```

Hooks run: trailing whitespace, EOF fixer, YAML lint, cargo fmt, cargo clippy, cargo check, prettier.

## CI/CD

GitHub Actions workflows are in `.github/workflows/ci.yml`:

| Job | What it runs |
|-----|-------------|
| `lint-rust` | clippy + rustfmt |
| `lint-frontend` | Next.js lint + TypeScript check |
| `test-rust` | `cargo test --workspace` |
| `test-frontend` | `npx vitest --run` |
| `build-rust` | `cargo build --release` |
| `build-frontend` | `npm run build` |
| `coverage` | cargo-tarpaulin + Codecov (main branch only) |

## Crate Layout

```
crates/
├── methode-domain/   # Shared types (zero deps)
├── methode-core/     # Agent reasoning loop + scheduler
├── methode-llm/      # LLM provider (Rig wrapper)
├── methode-tools/    # MCP tool registry (rmcp)
├── methode-memory/   # SQLite persistence + FTS5
├── methode-skills/   # Progressive disclosure skills
├── methode-api/      # Axum HTTP API
├── methode-web/      # Tavily/Exa search, Playwright browser
└── methode-voice/    # Minimax TTS
```

## Production Build

```bash
make build
# Binary: target/release/methode
# Static frontend: frontend/out/
```

For production, set `DATABASE_URL=sqlite:data/methode.db` and configure the server via environment variables or `config.toml`.
