# Methode — CI & Testing Strategy

## Principles

1. **Test the agent, not just the code** — tools, reasoning, and data paths must be tested
2. **Fast feedback** — unit tests in < 1s, integration in < 30s, e2e in < 5min
3. **Deterministic by default** — mock LLM responses in tool tests, mock external APIs
4. **Coverage gates** — 80%+ for core logic, critical paths enforced
5. **Rust + Next.js dual pipeline** — both stacks tested in CI

---

## Test Pyramid

```
         ╱╲
        ╱  ╲
       ╱ E2E╲       ← Playwright (browser), Agent scenarios (full stack)
      ╱──────╲
     ╱Integration╲    ← API endpoints, MCP tool execution, database, external APIs (mocked)
    ╱────────────╲
   ╱   Unit Tests   ╲   ← Core logic, data models, tool input validation, serialization
  ╱──────────────────╲
 ╱ Static Analysis    ╲  ← clippy, rustfmt, cargo check, next lint, type-check
╱──────────────────────╲
```

---

## 1. Static Analysis (Pre-merge Gate)

### Rust
| Tool | Command | Enforced |
|------|---------|----------|
| `cargo check` | `cargo check --workspace` | Always |
| `clippy` | `cargo clippy -- -D warnings` | Always |
| `rustfmt` | `cargo fmt --check` | Always |
| `cargo deny` | `cargo deny check` | Weekly (advisory + license) |
| `cargo udeps` | `cargo udeps` | PR (unused deps) |

### Next.js
| Tool | Command | Enforced |
|------|---------|----------|
| `next lint` | `npm run lint` | Always |
| `tsc` | `npx tsc --noEmit` | Always |
| `prettier` | `npx prettier --check` | Always |

---

## 2. Unit Tests

### Rust (`cargo test`)

**Location**: `src/*/tests/` (inline `#[cfg(test)]` modules)

| Test Area | What It Tests | Approach |
|-----------|--------------|----------|
| **Data models** | Validation, serialization round-trips, defaults | `proptest` for property-based testing |
| **Tool inputs** | Schema validation, edge cases, required fields | `serde_json::from_value` round-trips |
| **Business logic** | Expense calculations, health metric analysis, diet optimization | Pure function tests |
| **Memory operations** | FTS5 queries, CRUD, consolidation logic | In-memory SQLite |
| **Auth** | PIN hashing, session token validation, rate limiting | `tempfile` + SQLite |

**Target**: 90%+ coverage on `core/`, `data/` modules

### Next.js (Vitest)

**Location**: `src/*.test.ts` / `__tests__/`

| Test Area | What It Tests | Approach |
|-----------|--------------|----------|
| **Components** | Rendering, state, props, edge states | `@testing-library/react` |
| **Hooks** | Custom hooks, data fetching, state | `renderHook` |
| **Auth flow** | Login form, PIN validation, session | Mock API layer |

**Target**: 80%+ coverage on UI components

---

## 3. Integration Tests

### Rust

**Location**: `tests/` (cargo integration tests)

| Test Group | What It Tests | Setup |
|-----------|--------------|-------|
| **API endpoints** | Axum route handlers, response format, error codes | `axum::test` + in-memory SQLite |
| **MCP tool execution** | Tool call → execute → observation, error handling | Mock LLM provider |
| **Database** | Schema migrations, CRUD, FTS5 queries, concurrent access | Temp SQLite |
| **External API mocks** | Tavily/Exa/Minimax response parsing | `wiremock` or `httpmock` |

### Tool Execution Integration (Critical)

```rust
#[tokio::test]
async fn test_web_search_tool() {
    // Arrange: mock Tavily API
    let mut server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(/* fixture */));

    let tool = WebSearchTool::new(server.uri(), "test_key");
    let input = serde_json::json!({ "query": "test", "max_results": 2 });

    // Act
    let result = tool.call(input).await.unwrap();

    // Assert
    assert!(result.content[0].text.contains("test"));
}
```

---

## 4. End-to-End Tests

### Playwright (Browser Tests)

**Location**: `tests/e2e/playwright/`

| Test | Scenario |
|------|----------|
| **Auth flow** | Login with PIN → dashboard → logout |
| **Expense logging** | Fill form → submit → verify in list |
| **Health tracking** | Record weight → view trend chart |
| **Agent chat** | Send message → agent responds |
| **Responsive** | Mobile/tablet/desktop layouts |

### Agent Scenario Tests (Rust)

**Location**: `tests/e2e/scenarios/`

Simulate real agent interactions end-to-end with recorded LLM responses:

```rust
#[tokio::test]
async fn test_expense_logging_scenario() {
    // 1. Start agent with recorded LLM
    // 2. Send: "I spent $50 on groceries"
    // 3. Agent calls family_expense_log tool
    // 4. Assert: expense stored in DB
    // 5. Assert: agent responds with confirmation + optimization suggestion
}
```

---

## 5. CI Pipeline (GitHub Actions)

### Workflow: `ci.yml`

Trigger: `push` to main, `pull_request` to main

```yaml
jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: components: clippy, rustfmt
      - run: cargo clippy -- -D warnings
      - run: cargo fmt --check
      - uses: actions/setup-node@v4
      - run: npm ci
      - run: npm run lint

  test-rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --workspace
      - uses: taiki-e/install-action@cargo-tarpaulin
      - run: cargo tarpaulin --out xml --exclude-files tests/
      - uses: codecov/codecov-action@v4
        with: file: cobertura.xml

  test-frontend:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
      - run: npm ci
      - run: npx vitest --coverage
      - uses: codecov/codecov-action@v4

  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo build --release
      - uses: actions/setup-node@v4
      - run: npm ci
      - run: npm run build
      - uses: actions/upload-artifact@v4
        with:
          name: methode-binary
          path: target/release/methode-agent

  e2e:
    needs: [build, test-rust, test-frontend]
    runs-on: ubuntu-latest
    services:
      # Playwright browser service
    steps:
      - uses: actions/checkout@v4
      - run: cargo build --release
      - run: npm ci
      - run: npx playwright install
      - run: npx playwright test
      - uses: actions/upload-artifact@v4
        if: failure()
        with:
          name: playwright-screenshots
          path: tests/e2e/playwright/test-results/

  coverage:
    needs: [test-rust, test-frontend]
    if: always()
    runs-on: ubuntu-latest
    steps:
      - run: echo "Combined coverage check" # Consolidate Rust + JS coverage
```

### Workflow: `docker.yml`

Trigger: `release` published

```yaml
jobs:
  docker:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: docker build -t methode-agent:latest .
      - run: docker tag methode-agent:latest ghcr.io/.../methode-agent:${{ github.ref_name }}
      - run: docker push ghcr.io/.../methode-agent:${{ github.ref_name }}
```

---

## 6. Local Development

### Makefile

```makefile
.PHONY: lint test build ci

lint:
	cargo clippy -- -D warnings
	cargo fmt --check
	cd frontend && npm run lint

test:
	cargo test --workspace
	cd frontend && npx vitest

build:
	cargo build --release
	cd frontend && npm run build

ci: lint test build

coverage:
	cargo tarpaulin --out html
	cd frontend && npx vitest --coverage
```

### Pre-commit Hooks (optional)

```yaml
# .pre-commit-config.yaml
repos:
  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: v4.5.0
    hooks:
      - id: trailing-whitespace
      - id: end-of-file-fixer
  - repo: local
    hooks:
      - id: cargo-check
        name: cargo check
        entry: cargo check
        language: system
        types: [rust]
      - id: clippy
        name: clippy
        entry: cargo clippy -- -D warnings
        language: system
        types: [rust]
```

---

## 7. Test Infrastructure Patterns

### Mock LLM for Tool Tests

```rust
struct MockLlmProvider;
impl LlmProvider for MockLlmProvider {
    async fn complete(&self, _: &[Message]) -> Result<String> {
        // Return deterministic responses for tool tests
        Ok(r#"{"tool": "web_search", "args": {"query": "test"}}"#.into())
    }
}
```

### Mock External APIs

Use `wiremock` (Rust) or `msw` (Next.js) to mock Tavily, Exa, Minimax, and OpenCode Go API.

### Test Database Fixtures

```rust
async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    // Seed test data
    sqlx::query("INSERT INTO family_members ...").execute(&pool).await.unwrap();
    pool
}
```

---

## 8. Coverage Targets

| Module | Target | Critical Paths |
|--------|--------|----------------|
| `core/agent` | 85% | Reasoning loop, tool dispatch, error recovery |
| `core/planner` | 90% | Goal decomposition, schedule generation |
| `data/models` | 95% | Validation, serialization, constraints |
| `data/memory` | 90% | FTS5 queries, consolidation, TTL expiry |
| `tools/*` | 80% | Input validation, error handling, API responses |
| `api/routes` | 85% | Auth, rate limiting, response format |
| `frontend/*` | 80% | Auth flow, data display, form validation |
| **E2E scenarios** | 5-10 critical paths | Auth, expense log, health record, agent chat |

---

## 9. Performance & Stress Testing

| Test | Tool | Frequency |
|------|------|-----------|
| LLM response latency | `cargo bench` | Weekly |
| FTS5 query perf (1M+ memories) | `cargo bench` | Monthly |
| Concurrent user sessions | `oha` / `wrk` | Per release |
| Memory usage (24h uptime) | `valgrind` / `heaptrack` | Per release |
| SQLite WAL performance | Custom bench | Monthly |
