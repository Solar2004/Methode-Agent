# Skills Systems Research — Methode Agent

## Overview

Research conducted by **hiro (Data & Business Logic Lead)** on skill system designs for a modular, evolvable AI agent that grows with the family over time.

## Candidates Evaluated

### 1. Hermes Function Calling — ⭐ REFERENCE ARCHITECTURE

- **Stars**: 1.3k | **License**: MIT | **Stack**: Python
- **GitHub**: https://github.com/NousResearch/Hermes-Function-Calling
- **Focus**: Tool-calling via structured schema + XML tags

**Architecture**:
- Functions defined as typed schemas (name, description, parameters with JSON Schema)
- System prompt declares available tools inside `<tools>` XML tags
- Model calls tools via `<tool_call>` XML tags with JSON payload
- Tool results returned in `<tool_response>` tags
- Recursive loop: model calls tool → execute → return result → model continues

**Key Design Patterns**:
```
System Prompt:
  <tools> [{"type": "function", "function": {name, description, parameters}}] </tools>
  
Agent Response:
  <tool_call> {"name": "fn_name", "arguments": {...}} </tool_call>

Tool Result:
  <tool_response> {"name": "fn_name", "content": {...}} </tool_response>
```

**Hermes-3 Advanced**: Added GOAP (Goal-Oriented Action Planning) with `<scratch_pad>` reasoning:
- **Goal**: Restate the task
- **Actions**: Python-style function calls
- **Observation**: Summarized tool results
- **Reflection**: Evaluate relevance, parameters, task status

**Verdict**: Excellent reference for a schema-driven tool-calling system. The `<scratch_pad>` pattern is directly applicable to Methode's proactive decision loop.

---

### 2. Mem0 Skills — MODULAR PLUGIN PATTERN

- **Source**: https://github.com/mem0ai/mem0/tree/main/skills
- **Structure**: `skills/mem0-cli/`, `skills/mem0-vercel-ai-sdk/`, `skills/mem0/`

**Architecture**:
- Each skill is a self-contained directory
- Skills wrap integrations (CLI, Vercel AI SDK, core mem0)
- Skill directory at repo root suggests first-class concept
- Each skill likely has its own README, code, and configuration

**Verdict**: The directory-per-skill pattern is clean and adoptable. Each family domain (economy, health, diet, etc.) could be a skill directory.

---

### 3. Letta Skills & Subagents — HIERARCHICAL SKILLS

- **Source**: https://github.com/letta-ai/letta
- **Concept**: Skills and subagents as composable units

**Architecture**:
- Skills: Bundled capabilities (pre-built for memory, continual learning)
- Subagents: Specialized agents that can be handed off to
- `HandoffTool` for delegating to subagents
- Skills are loaded at agent creation time

**Pattern Example** (from BeeAI Framework, similar concept):
```python
# Handoff-based multi-agent skill system
main_agent = RequirementAgent(
    tools=[
        HandoffTool(knowledge_agent, name="KnowledgeLookup"),
        HandoffTool(weather_agent, name="WeatherLookup"),
    ]
)
```

**Verdict**: The handoff/subagent pattern is valuable for Methode. Each family domain could be a subagent with its own skill set.

---

### 4. OpenCode Agent Skills — TOOL-BASED SYSTEM

- **Source**: https://opencode.ai (the tool running this agent)
- **Pattern**: Tool-based capability system with documented schemas

**Key Observations**:
- Tools have: name, description, parameter schema (JSON Schema)
- Tools are listed in system prompt
- Agent selects tools based on task requirements
- Clean separation between tool definition and tool implementation
- Skills can be discovered and installed (via find-skills skill)

**Verdict**: The tool-based model where skills are discovered, loaded, and registered at runtime is the right pattern for Methode.

---

### 5. General Agent Skill Patterns (Research Summary)

| Pattern | Description | Best For |
|---------|-------------|----------|
| **Tool-calling** | Functions with typed schemas, called via structured output | Atomic actions (search, calculate, send) |
| **Subagent handoff** | Delegate to specialized agents | Complex domains (economy, health) |
| **Plugin directory** | Loadable modules from a registry | Extensibility, community skills |
| **Prompt injection** | Inject skill instructions into system prompt | Simple capabilities |
| **MCP (Model Context Protocol)** | Standardized tool protocol | Industry-compatible tools |
| **Scratchpad reasoning** | Goal/Action/Observation/Reflection loop | Proactive decision-making |

## Recommendation for Methode Agent

### Architecture: Hybrid Domain Skill System

```
skills/
├── registry/                 # Skill manifest & metadata
│   └── index.json            # { "economy": {...}, "health": {...}, ... }
├── economy/                  # Family finance domain
│   ├── manifest.json         # name, version, dependencies, triggers
│   ├── optimiser.rs          # Expense optimization algorithms
│   └── scanner.rs            # Bill scanning integration
├── medical/                  # Health tracking domain
│   ├── manifest.json
│   ├── tracker.rs            # Metrics tracking
│   └── proactivator.rs       # Proactive conversation triggers
├── diet/                     # Food & nutrition domain
│   ├── manifest.json
│   ├── analyzer.rs           # Nutritional analysis
│   └── planner.rs            # Meal planning
├── objectives/               # Life objectives domain
│   ├── manifest.json
│   ├── scheduler.rs          # Calendar integration
│   └── tracker.rs            # Progress tracking
├── education/                # Learning domain
│   ├── manifest.json
│   └── curriculum.rs         # Learning plan generation
└── core/                     # Shared skill infrastructure
    ├── scheduler.rs          # When to trigger each skill
    ├── lifecycle.rs          # Load/unload skill state
    └── permissions.rs        # Confirmation gates
```

### Key Design Decisions:

1. **Skills are Rust crates** (not scripts or plugins)
   - Each skill is a Rust module with a `Skill` trait
   - Compiled together (no hot-loading initially)
   - Later: WASM plugin system for hot-swappable skills

2. **Skill Manifest** (JSON schema per skill):
   ```json
   {
     "name": "economy",
     "version": "1.0.0",
     "triggers": ["daily_report", "bill_scanned", "optimization_request"],
     "requires_confirmation": true,
     "permissions": ["read_finances", "suggest_changes"],
     "dependencies": ["core/memory"]
   }
   ```

3. **Skill Trait** (in Rust):
   ```rust
   #[async_trait]
   pub trait Skill: Send + Sync {
       fn name(&self) -> &str;
       fn manifest(&self) -> &SkillManifest;
       async fn execute(&self, ctx: &Context, input: SkillInput) -> SkillResult;
       async fn can_trigger(&self, ctx: &Context, event: &Event) -> bool;
   }
   ```

4. **Proactive Trigger System**:
   - Skills declare what events they respond to (time-based, data-change, proactive)
   - Scheduler evaluates skill triggers every tick
   - Multiple skills can respond to same event (coordinated by priority)

5. **Confirmation Gates**:
   - Skills that modify family data require user confirmation
   - Read-only skills can operate freely
   - Confirmation via website response or voice

### Open Questions:
- Should skills be hot-loadable (WASM) or compiled in (native Rust)?
- How does the confirmation flow work across voice and web?
- What's the skill API stability contract?
- How to handle skill conflicts (two skills want to modify the same data)?
