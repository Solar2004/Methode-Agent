## Data Models

Methode uses **SQLite via sqlx** with 10 migration files covering all domains. All models are defined in `crates/methode-domain/` as pure Rust structs with serde serialization (zero dependencies).

### Domains

| Domain | Key Tables | Purpose |
|--------|-----------|---------|
| **Core** | `families`, `family_members`, `auth_sessions` | Family unit, member profiles (name, PIN hash, role), session auth |
| **Economy** | `expense_categories`, `expense_records`, `monthly_budgets` | Expense tracking, bill scanning, budget optimization |
| **Medical** | `health_metrics`, `sickness_reports`, `health_checkins` | Weight/BMI/sleep/activity tracking, illness logging |
| **Diet** | `food_categories`, `food_items`, `family_diet_config`, `member_diet_profiles`, `food_log` | Nutritional database, diet configuration, daily food logging |
| **Objectives** | `objectives`, `objective_status_log`, `scheduled_blocks`, `objective_interactions` | Life goals, daily scheduling, progress tracking |
| **Skills** | `skill_manifests`, `skill_states` | Progressive disclosure skill system (Hermes pattern) |
| **Memory** | `episodic_memory`, `long_term_memory`, `dream_cycle_logs` | Hybrid memory — episodic (auto-expiring) + long-term (topic-keyed upserts) |
| **Notifications** | `notifications` | Agent-to-frontend notification queue |
| **Study** | `study_plans`, `study_lessons` | Learning plans and lesson delivery |
| **Chat** | `conversations`, `chat_messages` | Agent conversation history |

### Auth

PIN-based login with **argon2id** hashing. Legacy plaintext PINs auto-upgrade on first successful login. Sessions use server-side token storage with expiry.

## Memory System

Hybrid approach inspired by Mem0 and Engram:

- **Episodic memory** — recent interactions with auto-expiry (`expires_at`). FTS5-indexed via triggers for full-text search.
- **Long-term memory** — consolidated knowledge with topic-keyed upserts (Engram pattern). Each topic evolves via `revision` counter. Supports `scope` for family vs. per-member scoping.
- **Dream cycle** — background consolidation: episodic → importance filter → long-term upsert. Logged in `dream_cycle_logs`.
- **Context builder** — `MemoryStore::build_context()` composites episodic + long-term results for agent prompt assembly.

## Skill System

Progressive disclosure (Hermes model) implemented in `crates/methode-skills/`:

- **Level 0 (Index)** — skill name + description in system prompt
- **Level 1 (On Demand)** — full skill body loaded via `skill_load` tool
- **Level 2 (Always)** — always in context for critical skills
- **Auto-creation** — agent can create new skills via `skill_create` after complex tasks
- **Per-member state** — `SkillState` tracks enabled/disabled, config, trigger count per member
