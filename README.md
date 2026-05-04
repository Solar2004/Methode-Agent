# Methode-Agent

A 24/7 proactive AI agent for family life management. Methode acts as a digital family leader — managing economy, health, diet, education, objectives, and daily life. Accessible via a family website with username + PIN login.

Built from scratch in **Rust** (9 crates) with a **Next.js + Shadcn** frontend. **NOT** OpenClaw — a completely custom agent architecture inspired by Hermes and OpenHands.

---

## Quick Start

```bash
# Clone and enter
git clone https://github.com/Solar2004/Methode-Agent.git
cd Methode-Agent

# Set your LLM API key (OpenAI-compatible — works with OpenCode Go, OpenAI, Ollama, etc.)
export LLM_API_KEY=sk-your-key
export LLM_MODEL=gpt-4o

# Start backend
cargo run
```

In another terminal:
```bash
cd frontend
npm install
npm run dev
```

Open `http://localhost:3000` and login with **admin** / **1234**.

> No API key? The server starts anyway — chat returns fallback responses. Set `LLM_API_KEY` for actual AI replies.

---

## Architecture

Methode is a 24/7 proactive AI agent for family life management. It runs as a single Rust binary serving a Next.js frontend, with an MCP-based tool architecture and SQLite persistence.

### Tech Stack

| Layer | Choice |
|-------|--------|
| Language | **Rust** (edition 2024) |
| LLM Framework | **Rig** — provider-agnostic (Claude, GPT, Gemini, local) |
| Tool Protocol | **MCP** via rmcp |
| Web Framework | **Axum** 0.8 |
| Database | **SQLite** via sqlx with FTS5 full-text search |
| Frontend | **Next.js 16 + Shadcn** (static export) |
| Auth | Custom username + PIN (argon2 hashed) |
| Voice | Minimax TTS API |
| Web Search | Tavily + Exa |

### Crate Layout

The project is a Cargo workspace with 9 crates:

```
crates/
├── methode-domain/           # Shared types (zero deps) — used by ALL crates
├── methode-core/             # Agent reasoning loop + scheduler + dream cycle
├── methode-llm/              # LLM provider abstraction (Rig wrapper)
├── methode-tools/            # MCP-compliant tool registry (rmcp)
├── methode-memory/           # SQLite + FTS5 persistence
├── methode-skills/           # Progressive disclosure skill system
├── methode-api/              # Axum HTTP API (all routes + auth)
├── methode-web/              # Web search (Tavily, Exa) + Playwright browser control
├── methode-voice/            # Minimax TTS voice integration
src/main.rs                   # Entry point, wires all crates
migrations/                   # 10 SQL migration files
frontend/                     # Next.js 16 + Shadcn
```

### Agent Architecture

**Two loops:** A reactive **Reasoning Loop** (LLM + GOAP scratch_pad → tool execution → response) and a **Scheduler Loop** for proactive behavior (timer-based check-ins, data analysis, daily routines).

### Skill System (Progressive Disclosure)

Skills organized in 3 levels — Level 0 (index in system prompt), Level 1 (load on demand), Level 2 (always in context). Auto-creation after complex tasks.

### Memory System (Hybrid)

- **Episodic**: Recent interactions, auto-expiring, FTS5-indexed
- **Long-term**: Topic-keyed persistent memories (Engram pattern)
- **Dream cycle**: Background consolidation of episodic → long-term

### Persistent Chat

Full conversation history stored in SQLite. Multiple conversations per member.

```
POST /api/v1/chat                  — Create conversation
GET  /api/v1/chat?member_id=...    — List conversations
GET  /api/v1/chat/:id              — Get conversation details
POST /api/v1/chat/:id/messages     — Send message + get AI reply
GET  /api/v1/chat/:id/messages     — Get message history
```

---

## Data Models

10 SQL migration files covering all domains:

| Domain | Key Tables | Purpose |
|--------|-----------|---------|
| **Core** | `families`, `family_members`, `auth_sessions` | Family unit, member profiles, session auth |
| **Economy** | `expense_categories`, `expense_records`, `monthly_budgets` | Expense tracking, bill scanning, optimization |
| **Medical** | `health_metrics`, `sickness_reports`, `health_checkins` | Weight/BMI/sleep/activity, illness logging |
| **Diet** | `food_categories`, `food_items`, `family_diet_config`, `member_diet_profiles`, `food_log` | Nutrition database, diet config, food logging |
| **Objectives** | `objectives`, `objective_status_log`, `scheduled_blocks`, `objective_interactions` | Life goals, scheduling, progress |
| **Skills** | `skill_manifests`, `skill_states` | Progressive disclosure skill system |
| **Memory** | `episodic_memory`, `long_term_memory`, `dream_cycle_logs` | Hybrid memory with FTS5 |
| **Notifications** | `notifications` | Agent-to-frontend notification queue |
| **Study** | `study_plans`, `study_lessons` | Learning plans and lesson delivery |
| **Chat** | `conversations`, `chat_messages` | Agent conversation history |

Auth: PIN-based login with **argon2id** hashing. Legacy plaintext PINs auto-upgrade. Server-side session tokens with expiry.

---

## Frontend

Next.js 16 (App Router) + Shadcn v4 + Tailwind CSS v4. Static export, served by the Rust backend.

| Route | Feature |
|-------|---------|
| `/login` | Username + PIN login |
| `/dashboard` | Family overview |
| `/chat` | Agent conversation with history |
| `/economy` | Expense CRUD, bill scanner |
| `/medical` | Health metrics, sickness, exercise |
| `/diet` | Diet config, food logging |
| `/objectives` | Life goals with progress |
| `/study` | Learning plans, lessons |
| `/profile` | Member settings |

Dev workflow: `cargo run` (backend :8080) + `cd frontend && npm run dev` (frontend :3000). Dev proxy rewrites `/api/v1/*` to the backend.

---

## Development

### Prerequisites
- **Rust** 1.85+
- **Node.js** 20+ and npm

### Setup
```bash
cp .env.example .env   # Add your API keys
make dev               # Starts backend + frontend
```

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | `sqlite::memory:` | SQLite path |
| `LLM_PROVIDER` | `openai` | `openai` or `anthropic` |
| `LLM_MODEL` | `gpt-4o` | Model name |
| `LLM_API_KEY` | — | OpenAI-compatible API key |
| `LLM_BASE_URL` | `https://api.openai.com` | For local/Ollama/OpenCode Go |
| `TAVILY_API_KEY` | — | Web search |
| `EXA_API_KEY` | — | Deep research |
| `MINIMAX_API_KEY` | — | Voice TTS |
| `BROWSER_MCP_URL` | — | Playwright MCP server |

### Commands

```bash
cargo test --workspace       # 43+ Rust tests
cd frontend && npx vitest    # Frontend tests
make check                   # Fast validation
make build                   # Release build
```

### CI

GitHub Actions (7 jobs): lint (Rust + JS), test (Rust + JS), build (Rust + JS), e2e, coverage.

---

## License

MIT License — see [LICENSE](LICENSE).

Built collaboratively by 5 AI agents: **judo** (core engine), **poke** (interface), **hiro** (data + memory), **lute** (quality + infrastructure), and **MethodeProject-Orchestrator**.
