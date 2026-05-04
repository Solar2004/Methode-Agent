# Methode-Agent — Project Brief

## Vision
A 24/7 proactive AI agent that acts as the "leader" of a family — managing economy, health, diet, education, and daily life. Accessible via a family website where members log in with a username + PIN.

## Core Components

### 1. Family Website (Frontend)
- **Tech**: Shadcn + GitHub boilerplate
- **Auth**: Username + simple PIN (family-style)
- **Role-based profiles**: Each family member has their own profile
- **Live updates**: Agent can create HTML artifacts in the same style; all data persists (not in-memory)
- **Agent can modify the frontend**: Either via artifact HTML or by triggering a new build

### 2. Methode Agent (Backend — Custom Rust)
- **NOT OpenClaw** — we build our own from scratch in Rust
- **Architecture**: Research existing systems (Hermes, OpenHands, etc.) and design something better
- **Runs 24/7** on a backend server
- **Proactive**: Doesn't wait for commands — initiates conversations, checks data, makes suggestions

### 3. Web Access Layer
- **Tavily API** — web search
- **Exa API** — research-grade web data
- **Scraping** — direct web scraping capabilities
- **Browser Control (MCP/Playwright)** — interact with web pages (not just read, but act)

### 4. Skills System
- Agent evolves with the family over time
- Skills are modules the agent learns/acquires
- Like Hermes skill system — but custom

### 5. Memory System
- Research best options (Engram, MemGPT, etc.)
- Must persist across sessions
- Hierarchical: short-term + long-term + episodic

### 6. Voice Chat
- **Minimax Voice API** for voice conversations
- Agent can talk to each family member individually
- Global knowledge, individual conversations

---

## Feature Pages

### A. Economic Page
Agent tracks and optimizes family finances:
| Category | Type | Details |
|----------|------|---------|
| Base Expenses | Global | Water, gas, electricity, rent |
| Food | Global | Weekly/monthly tracking, health analysis, diet planning |
| Transport | Global | Gasoline, maintenance, tolls |
| Hobbies/Parties | Global | Family entertainment |
| Savings | Global | Optimization targets |
| Investments | Global | Strategy suggestions |
| Utilitaries | Per-member | Clothes, household items |
| Medical | Per-member | Medicine, supplements |
| Secures | Global | Car, dental, insurance |
| **AI Bill Scanner** | — | Scan bills via phone camera → AI reads & logs (OpenCode Go API) |
| **Optimization** | — | Suggests hobby money, utility money per member — optimizes global expenses |

### B. Medical Center Page
Tracks per-member health:
- Weight, height, BMI
- Sleep hours & schedule
- Physical activity hours & type
- Water intake
- Sickness reports (logged, only important ones → memory)
- **AI proactive** — starts conversations about health, asks if feeling good, suggests improvements
- Subpage: Physical exercise guidance & tracking

### C. Food / Diet Page
- Family diet configuration (static unless agent proposes change + confirmation)
- Categories: Vegetables, Lacteal (milk, yogurt, cheese, butter), Animal Meat, Fish, Fruits, Carbohydrates, Extras (sugar, salt, honey, royal honey)
- Fasting: if they fast, how many meals, hours
- **Live analysis**: Shows what the diet causes — benefits, risks, deficiencies
- Agent suggests dietary changes (needs confirmation to modify)
- Graphs of nutritional impact
- Per-member personalization based on age, weight, height, phenotype

### D. Objectives Page
- Each member has life objectives (e.g. learn Portuguese, become fit, learn investing)
- **Calendar & Schedule**: Agent creates daily schedules to work on objectives
- **Skill trigger**: Every interaction with a member triggers the objectives skill
- Voice messages, content delivery, research for each objective
- Agent tracks progress and adjusts plans

### E. Study Page
- Language learning, skill acquisition
- Agent provides voice messages, materials, content
- Integrated with calendar/schedule
- Research-backed learning plans

---

## Technical Requirements

### Agent Architecture (Rust)
- Custom agent (not OpenClaw)
- Modular skill system
- Memory system (hierarchical)
- Web access layer (Tavily + Exa combined)
- Browser control (MCP/Playwright)
- Voice API integration (Minimax)
- 24/7 uptime

### Frontend
- Shadcn-based
- Auth: username + PIN
- All pages served by the backend
- Agent can modify UI via HTML artifacts (same style) or real builds

### Backend
- Rust server
- AI integration (OpenCode Go API for scanning, LLM for decisions)
- Persistent storage (not in-memory — survives restarts)
- Live data updates

---

## Research Needed
- Agent architectures: Hermes, OpenHands, others
- Memory systems: Engram, MemGPT, Memary, etc.
- Web interaction: MCP protocol, Playwright, browser automation
- Rust AI agent frameworks
- OpenHands architecture: https://github.com/OpenHands/OpenHands
- Tavily + Exa API patterns
- Minimax Voice API integration
- Skill systems for AI agents
- Existing repos for any of these modules
