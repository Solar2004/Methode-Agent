# Methode-Agent — Data Models Design

**Author**: hiro (Data & Business Logic Lead)
**Status**: Final — approved
**Stack**: Rust + sqlx + SQLite (FTS5) + serde

---

## 1. Core Shared Types

```rust
// crates/methode-domain/src/core.rs

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

pub type MemberId = Uuid;
pub type SkillId = Uuid;
pub type SessionId = Uuid;
pub type ExpenseId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Timestamps {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Currency {
    Usd,
    Eur,
    Brl,   // Brazilian Real — primary target
    Ars,   // Argentine Peso
    // extendable
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Month {
    January, February, March, April, May, June,
    July, August, September, October, November, December,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Money {
    pub amount: f64,           // stored as decimal, displayed as needed
    pub currency: Currency,
}
```

**SQL**:
```sql
-- No separate table for core types — they're embedded or use TEXT storage.
-- Money stored as (amount REAL, currency TEXT) in consuming tables.
```

---

## 2. Family Member & Auth

```rust
// crates/methode-domain/src/member.rs

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Family {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FamilyMember {
    pub id: MemberId,
    pub family_id: Uuid,
    pub name: String,
    pub pin_hash: String,          // argon2 hash, not stored plaintext
    pub role: MemberRole,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Admin,       // full system access
    Parent,      // can confirm agent suggestions
    Child,       // view-only or limited
    Teen,        // limited with some permissions
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MemberProfile {
    pub member_id: MemberId,
    pub nickname: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub phenotype: Option<String>,       // ectomorph/mesomorph/endomorph
    pub preferences: MemberPreferences,  // JSON column
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberPreferences {
    pub theme: Option<String>,           // light/dark
    pub language: Option<String>,        // pt-BR, en, es
    pub notification_enabled: bool,
}

/// Session store (server-side, cookie-based)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuthSession {
    pub id: SessionId,
    pub member_id: MemberId,
    pub token_hash: String,              // sha256 of session token
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
```

**SQL**:
```sql
CREATE TABLE families (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE family_members (
    id          TEXT PRIMARY KEY,         -- UUID v4
    family_id   TEXT NOT NULL REFERENCES families(id),
    name        TEXT NOT NULL,
    pin_hash    TEXT NOT NULL,
    role        TEXT NOT NULL DEFAULT 'child',
    avatar_url  TEXT,
    is_active   INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE member_profiles (
    member_id   TEXT PRIMARY KEY REFERENCES family_members(id),
    nickname    TEXT,
    birth_date  TEXT,
    phenotype   TEXT,
    preferences TEXT NOT NULL DEFAULT '{}'  -- JSON
);

CREATE TABLE auth_sessions (
    id          TEXT PRIMARY KEY,
    member_id   TEXT NOT NULL REFERENCES family_members(id),
    token_hash  TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_sessions_member ON auth_sessions(member_id);
```

---

## 3. Notifications

```rust
// crates/methode-domain/src/notification.rs

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Notification {
    pub id: Uuid,
    pub member_id: Option<Uuid>,  // NULL = broadcast to all family
    pub title: String,
    pub body: String,
    pub notification_type: NotificationType,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    Checkin,
    DataUpdate,
    Suggestion,
    Alert,
}
```

**SQL**:
```sql
CREATE TABLE notifications (
    id                TEXT PRIMARY KEY,
    member_id         TEXT REFERENCES family_members(id),
    title             TEXT NOT NULL,
    body              TEXT NOT NULL,
    notification_type TEXT NOT NULL,
    is_read           INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_notifications_member ON notifications(member_id);
CREATE INDEX idx_notifications_read ON notifications(is_read);
```

---

## 4. Economy / Expenses

```rust
// crates/methode-domain/src/economy.rs

/// A global expense category (water, gas, rent, etc.)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExpenseCategory {
    pub id: ExpenseId,
    pub name: String,                     // "water", "rent", "food", etc.
    pub category_type: ExpenseCategory,
    pub is_global: bool,                  // true = family-wide, false = per-member
    pub icon: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseCategory {
    Base,        // water, gas, electricity, rent
    Food,
    Transport,   // gasoline, maintenance, tolls
    Hobby,
    Savings,
    Investment,
    Utilitary,   // per-member: clothes, household
    Medical,     // per-member: medicine, supplements
    Secure,      // insurance, dental, car
}

/// A single expense record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExpenseRecord {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub member_id: Option<MemberId>,       // NULL for global expenses
    pub amount: f64,
    pub currency: String,
    pub description: String,
    pub recorded_at: NaiveDate,
    pub is_recurring: bool,
    pub recurring_period: Option<RecurringPeriod>,
    pub bill_image_path: Option<String>,   // from AI bill scanner
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecurringPeriod {
    Monthly,
    Weekly,
    Yearly,
    Biweekly,
}

/// Monthly budget / optimization targets
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MonthlyBudget {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub member_id: Option<MemberId>,
    pub year: i32,
    pub month: Month,
    pub planned_amount: f64,
    pub actual_amount: f64,                // computed from ExpenseRecord aggregation
    pub notes: Option<String>,
}

/// AI optimization suggestion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationSuggestion {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub suggestion_type: SuggestionType,
    pub current_amount: f64,
    pub suggested_amount: f64,
    pub rationale: String,
    pub impact: String,                    // "saves ~$50/month"
    pub is_applied: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionType {
    Reduce,
    Eliminate,
    Negotiate,
    Substitute,
    Reallocate,
}
```

**SQL**:
```sql
CREATE TABLE expense_categories (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    expense_type TEXT NOT NULL,
    is_global   INTEGER NOT NULL DEFAULT 1,
    icon        TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE expense_records (
    id              TEXT PRIMARY KEY,
    category_id     TEXT NOT NULL REFERENCES expense_categories(id),
    member_id       TEXT REFERENCES family_members(id),
    amount          REAL NOT NULL,
    currency        TEXT NOT NULL DEFAULT 'BRL',
    description     TEXT NOT NULL,
    recorded_at     TEXT NOT NULL,               -- date only
    is_recurring    INTEGER NOT NULL DEFAULT 0,
    recurring_period TEXT,
    bill_image_path TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_expenses_member ON expense_records(member_id);
CREATE INDEX idx_expenses_date ON expense_records(recorded_at);
CREATE INDEX idx_expenses_category ON expense_records(category_id);

CREATE TABLE monthly_budgets (
    id              TEXT PRIMARY KEY,
    category_id     TEXT NOT NULL REFERENCES expense_categories(id),
    member_id       TEXT REFERENCES family_members(id),
    year            INTEGER NOT NULL,
    month           INTEGER NOT NULL,            -- 1-12
    planned_amount  REAL NOT NULL,
    actual_amount   REAL NOT NULL DEFAULT 0,
    notes           TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(category_id, member_id, year, month)
);

-- FTS5 for searching expense descriptions
CREATE VIRTUAL TABLE expense_records_fts USING fts5(
    description, category_name UNINDEXED,
    content='expense_records', content_rowid='rowid'
);
```

---

## 5. Medical / Health

```rust
// crates/methode-domain/src/medical.rs

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct HealthMetrics {
    pub id: Uuid,
    pub member_id: MemberId,
    pub recorded_at: NaiveDate,
    pub weight_kg: Option<f64>,
    pub height_cm: Option<f64>,           // rarely changes, but tracked
    pub bmi: Option<f64>,                 // computed
    pub sleep_hours: Option<f64>,
    pub sleep_quality: Option<SleepQuality>,
    pub activity_minutes: Option<i32>,
    pub activity_type: Option<String>,
    pub water_ml: Option<i32>,
    pub notes: Option<String>,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SleepQuality {
    Poor,
    Fair,
    Good,
    Excellent,
}

/// Sickness/illness report (only important ones → memory)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SicknessReport {
    pub id: Uuid,
    pub member_id: MemberId,
    pub symptoms: String,               // comma-separated
    pub severity: Severity,
    pub started_at: NaiveDate,
    pub ended_at: Option<NaiveDate>,
    pub notes: Option<String>,
    pub is_resolved: bool,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Mild,
    Moderate,
    Severe,
}

/// Proactive check-in record (agent asked member about health)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct HealthCheckin {
    pub id: Uuid,
    pub member_id: MemberId,
    pub agent_message: String,
    pub member_response: Option<String>,
    pub mood: Option<String>,
    pub created_at: DateTime<Utc>,
}
```

**SQL**:
```sql
CREATE TABLE health_metrics (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    recorded_at     TEXT NOT NULL,               -- date
    weight_kg       REAL,
    height_cm       REAL,
    bmi             REAL,
    sleep_hours     REAL,
    sleep_quality   TEXT,
    activity_minutes INTEGER,
    activity_type   TEXT,
    water_ml        INTEGER,
    notes           TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_health_member ON health_metrics(member_id);
CREATE INDEX idx_health_date ON health_metrics(recorded_at);

CREATE TABLE sickness_reports (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    symptoms        TEXT NOT NULL,
    severity        TEXT NOT NULL,
    started_at      TEXT NOT NULL,
    ended_at        TEXT,
    notes           TEXT,
    is_resolved     INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE health_checkins (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    agent_message   TEXT NOT NULL,
    member_response TEXT,
    mood            TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
```

---

## 6. Diet / Food & Nutrition

```rust
// crates/methode-domain/src/diet.rs

/// Food category (static reference data)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FoodCategory {
    pub id: Uuid,
    pub name: String,                    // "Vegetables", "Lacteal", etc.
    pub description: Option<String>,
    pub sort_order: i32,
}

/// A food item within a category
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FoodItem {
    pub id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub serving_size: String,            // "100g", "1 cup", "1 unit"
    pub calories: Option<f64>,
    pub protein_g: Option<f64>,
    pub carbs_g: Option<f64>,
    pub fat_g: Option<f64>,
    pub fiber_g: Option<f64>,
    pub vitamins: Option<String>,        // JSON: {"vitamin_c": "45mg", ...}
    pub is_active: bool,
}

/// Family-level diet configuration
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FamilyDietConfig {
    pub id: Uuid,
    pub is_active: bool,
    pub allows_fasting: bool,
    pub fasting_meals_per_day: Option<i32>,
    pub fasting_hours: Option<i32>,
    pub restrictions: Option<String>,    // JSON array: ["no_pork", "lactose_free"]
    pub custom_notes: Option<String>,
    pub proposed_by_agent: Option<String>, // JSON: agent's pending proposal
    pub proposed_at: Option<DateTime<Utc>>,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MemberDietProfile {
    pub member_id: MemberId,
    pub config_id: Uuid,                 // references FamilyDietConfig
    pub daily_calorie_target: Option<i32>,
    pub protein_target_g: Option<f64>,
    pub carb_target_g: Option<f64>,
    pub fat_target_g: Option<f64>,
    pub allergies: Option<String>,       // JSON array
    pub preferences: Option<String>,     // JSON array
    pub timestamps: Timestamps,
}

/// Daily food log (what a member actually ate)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FoodLogEntry {
    pub id: Uuid,
    pub member_id: MemberId,
    pub food_item_id: Uuid,
    pub meal: Meal,
    pub serving_count: f64,
    pub logged_at: NaiveDate,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Meal {
    Breakfast,
    Lunch,
    Dinner,
    Snack,
    FastingMeal,
}
```

**SQL**:
```sql
CREATE TABLE food_categories (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE food_items (
    id            TEXT PRIMARY KEY,
    category_id   TEXT NOT NULL REFERENCES food_categories(id),
    name          TEXT NOT NULL,
    serving_size  TEXT NOT NULL,
    calories      REAL,
    protein_g     REAL,
    carbs_g       REAL,
    fat_g         REAL,
    fiber_g       REAL,
    vitamins      TEXT,                    -- JSON
    is_active     INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE family_diet_config (
    id                  TEXT PRIMARY KEY,
    is_active           INTEGER NOT NULL DEFAULT 1,
    allows_fasting      INTEGER NOT NULL DEFAULT 0,
    fasting_meals_per_day INTEGER,
    fasting_hours       INTEGER,
    restrictions        TEXT,
    custom_notes        TEXT,
    proposed_by_agent   TEXT,              -- JSON: pending proposal
    proposed_at         TEXT,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE member_diet_profiles (
    member_id           TEXT PRIMARY KEY REFERENCES family_members(id),
    config_id           TEXT NOT NULL REFERENCES family_diet_config(id),
    daily_calorie_target INTEGER,
    protein_target_g    REAL,
    carb_target_g       REAL,
    fat_target_g        REAL,
    allergies           TEXT,
    preferences         TEXT,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE food_log (
    id            TEXT PRIMARY KEY,
    member_id     TEXT NOT NULL REFERENCES family_members(id),
    food_item_id  TEXT NOT NULL REFERENCES food_items(id),
    meal          TEXT NOT NULL,
    serving_count REAL NOT NULL DEFAULT 1,
    logged_at     TEXT NOT NULL,           -- date
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_foodlog_member ON food_log(member_id);
CREATE INDEX idx_foodlog_date ON food_log(logged_at);
```

---

## 7. Life Objectives

```rust
// crates/methode-domain/src/objectives.rs

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Objective {
    pub id: Uuid,
    pub member_id: MemberId,
    pub title: String,
    pub description: Option<String>,
    pub category: ObjectiveCategory,
    pub priority: i32,                     // 1-5
    pub target_date: Option<NaiveDate>,
    pub status: ObjectiveStatusValue,
    pub progress_pct: f64,                 // 0.0 - 100.0
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveCategory {
    Language,       // "learn Portuguese"
    Fitness,        // "become fit"
    Finance,        // "learn investing"
    Education,      // "learn to code"
    Health,         // "improve sleep"
    Career,         // "get promoted"
    Personal,       // "read 20 books"
    Custom(String), // extensible
}

/// Status change history for agent tracking
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ObjectiveStatusLog {
    pub id: Uuid,
    pub objective_id: Uuid,
    pub status: ObjectiveStatusValue,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveStatusValue {
    Active,
    Completed,
    Paused,
}

/// Agent-created daily schedule for objective work
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ScheduledBlock {
    pub id: Uuid,
    pub member_id: MemberId,
    pub objective_id: Uuid,
    pub date: NaiveDate,
    pub start_time: Option<String>,        // "14:00"
    pub duration_minutes: i32,
    pub activity: String,                  // "Portuguese Duolingo lesson"
    pub resource_url: Option<String>,
    pub is_completed: bool,
    pub created_by_agent: bool,
    pub timestamps: Timestamps,
}

/// Skill triggered per interaction
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ObjectiveInteraction {
    pub id: Uuid,
    pub member_id: MemberId,
    pub objective_id: Uuid,
    pub interaction_type: String,          // "voice_message", "content", "research"
    pub agent_message: String,
    pub member_feedback: Option<String>,
    pub duration_minutes: Option<i32>,
    pub created_at: DateTime<Utc>,
}
```

**SQL**:
```sql
CREATE TABLE objectives (
    id            TEXT PRIMARY KEY,
    member_id     TEXT NOT NULL REFERENCES family_members(id),
    title         TEXT NOT NULL,
    description   TEXT,
    category      TEXT NOT NULL,
    priority      INTEGER NOT NULL DEFAULT 3,
    target_date   TEXT,
    status        TEXT NOT NULL DEFAULT 'not_started',
    progress_pct  REAL NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_objectives_member ON objectives(member_id);

CREATE TABLE scheduled_blocks (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    objective_id    TEXT NOT NULL REFERENCES objectives(id),
    date            TEXT NOT NULL,
    start_time      TEXT,
    duration_minutes INTEGER NOT NULL,
    activity        TEXT NOT NULL,
    resource_url    TEXT,
    is_completed    INTEGER NOT NULL DEFAULT 0,
    created_by_agent INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_schedules_member ON scheduled_blocks(member_id);
CREATE INDEX idx_schedules_date ON scheduled_blocks(date);

CREATE TABLE objective_interactions (
    id                TEXT PRIMARY KEY,
    member_id         TEXT NOT NULL REFERENCES family_members(id),
    objective_id      TEXT REFERENCES objectives(id),
    interaction_type  TEXT NOT NULL,
    agent_message     TEXT NOT NULL,
    member_feedback   TEXT,
    duration_minutes  INTEGER,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);
```

---

## 8. Skill System

```rust
// crates/methode-domain/src/skills.rs

/// Registered skill manifests
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SkillManifest {
    pub id: SkillId,
    pub name: String,                      // "economy", "medical", "diet"
    pub version: String,                   // semver
    pub description: String,
    pub body: Option<String>,              // full skill content (loaded on demand)
    pub references: String,                // JSON array of paths to reference files
    pub trigger_phrases: String,           // JSON array: ["budget", "spending"]
    pub load_level: LoadLevel,
    pub requires_confirmation: bool,
    pub triggers: String,                  // JSON array: ["daily_report", "bill_scanned"]
    pub permissions: String,               // JSON array: ["read_finances", "suggest_changes"]
    pub dependencies: String,              // JSON array: ["core/memory"]
    pub created_by: String,                // "built-in" | "agent-created" | "installed"
    pub is_enabled: bool,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadLevel {
    Index,       // just name + description in system prompt
    OnDemand,    // loaded when needed
    Always,      // always in context
}

/// Per-skill state (enabled/disabled per member, custom config)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SkillState {
    pub id: Uuid,
    pub skill_id: SkillId,
    pub member_id: Option<MemberId>,        // NULL = global config
    pub is_enabled: bool,
    pub config: Option<String>,             // JSON: per-skill configuration
    pub last_triggered: Option<DateTime<Utc>>,
    pub trigger_count: i64,
    pub timestamps: Timestamps,
}

/// Agent-created skills (auto-creation after complex tasks)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CustomSkill {
    pub id: SkillId,
    pub created_by: MemberId,
    pub name: String,
    pub prompt_template: String,
    pub example_usage: Option<String>,
    pub is_approved: bool,
    pub timestamps: Timestamps,
}
```

**SQL**:
```sql
CREATE TABLE skill_manifests (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL UNIQUE,
    version             TEXT NOT NULL DEFAULT '1.0.0',
    description         TEXT NOT NULL,
    body                TEXT,
    references          TEXT NOT NULL DEFAULT '[]',    -- JSON array
    trigger_phrases     TEXT NOT NULL DEFAULT '[]',    -- JSON array
    load_level          TEXT NOT NULL DEFAULT 'index',
    requires_confirmation INTEGER NOT NULL DEFAULT 0,
    triggers            TEXT NOT NULL DEFAULT '[]',    -- JSON array
    permissions         TEXT NOT NULL DEFAULT '[]',    -- JSON array
    dependencies        TEXT NOT NULL DEFAULT '[]',    -- JSON array
    created_by          TEXT NOT NULL DEFAULT 'built-in',
    is_enabled          INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE skill_states (
    id              TEXT PRIMARY KEY,
    skill_id        TEXT NOT NULL REFERENCES skill_manifests(id),
    member_id       TEXT REFERENCES family_members(id),
    is_enabled      INTEGER NOT NULL DEFAULT 1,
    config          TEXT,
    last_triggered  TEXT,
    trigger_count   INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(skill_id, member_id)
);
```

---

## 9. Memory System

```rust
// crates/methode-domain/src/memory.rs

/// Episodic memory — what happened in the most recent interactions
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EpisodicMemory {
    pub id: Uuid,
    pub member_id: Option<MemberId>,         // NULL = system-level event
    pub event_type: String,                  // "conversation", "observation", "decision"
    pub content: String,                     // the memory content
    pub context: Option<String>,             // JSON: extra metadata
    pub importance: f64,                     // 0.0 - 1.0, for consolidation
    pub expires_at: Option<DateTime<Utc>>,   // after this, consolidated or deleted
    pub created_at: DateTime<Utc>,
}

/// Long-term memory — consolidated from episodic, persists indefinitely
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LongTermMemory {
    pub id: Uuid,
    pub member_id: Option<MemberId>,
    pub scope: String,                       // "family" | "member:<id>"
    pub topic_key: String,                   // stable key for upserts (Engram pattern)
    pub memory_type: MemoryType,
    pub content: String,                     // structured: What / Why / Where / Learned
    pub source_episodes: String,             // JSON array of episodic IDs
    pub confidence: f64,                     // 0.0 - 1.0
    pub embedding: Option<Vec<f64>>,         // for semantic search
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    Fact,          // objective truth: "Water bill is $50/month"
    Preference,    // "Maria prefers dark chocolate"
    Pattern,       // "Every Tuesday, family goes out for pizza"
    Decision,      // "Switched internet provider to save $20/month"
    Goal,          // "Learn Portuguese by December"
    Event,         // "Had a fever on March 3"
}

/// Dream cycle log — records of periodic consolidation runs
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DreamCycleLog {
    pub id: Uuid,
    pub run_at: DateTime<Utc>,
    pub episodic_processed: i64,
    pub long_term_created: i64,
    pub episodic_pruned: i64,
    pub duration_ms: i64,
    pub status: String,                      // "success", "partial", "failed"
    pub errors: Option<String>,
}
```

**SQL**:
```sql
-- Episodic memory: recent, auto-expiring, high volume
CREATE TABLE episodic_memory (
    id          TEXT PRIMARY KEY,
    member_id   TEXT REFERENCES family_members(id),
    event_type  TEXT NOT NULL,
    content     TEXT NOT NULL,
    context     TEXT,                        -- JSON
    importance  REAL NOT NULL DEFAULT 0.5,
    expires_at  TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_episodic_member ON episodic_memory(member_id);
CREATE INDEX idx_episodic_expires ON episodic_memory(expires_at);
CREATE INDEX idx_episodic_type ON episodic_memory(event_type);

-- FTS5 for episodic content search
CREATE VIRTUAL TABLE episodic_memory_fts USING fts5(
    content, event_type UNINDEXED,
    content='episodic_memory', content_rowid='rowid'
);

-- Long-term memory: persistent, topic-keyed for upserts
CREATE TABLE long_term_memory (
    id              TEXT PRIMARY KEY,
    member_id       TEXT REFERENCES family_members(id),
    scope           TEXT NOT NULL DEFAULT 'family',
    topic_key       TEXT NOT NULL,
    memory_type     TEXT NOT NULL,
    content         TEXT NOT NULL,
    source_episodes TEXT NOT NULL DEFAULT '[]',  -- JSON array
    confidence      REAL NOT NULL DEFAULT 1.0,
    embedding       TEXT,                       -- stored as binary f32 vector
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_ltm_topic ON long_term_memory(topic_key);
CREATE INDEX idx_ltm_member ON long_term_memory(member_id);
CREATE INDEX idx_ltm_type ON long_term_memory(memory_type);

-- FTS5 for long-term memory search
CREATE VIRTUAL TABLE long_term_memory_fts USING fts5(
    content, topic_key, memory_type UNINDEXED,
    content='long_term_memory', content_rowid='rowid'
);

-- Dream cycle logs
CREATE TABLE dream_cycle_logs (
    id                  TEXT PRIMARY KEY,
    run_at              TEXT NOT NULL DEFAULT (datetime('now')),
    episodic_processed  INTEGER NOT NULL DEFAULT 0,
    long_term_created   INTEGER NOT NULL DEFAULT 0,
    episodic_pruned     INTEGER NOT NULL DEFAULT 0,
    duration_ms         INTEGER NOT NULL DEFAULT 0,
    status              TEXT NOT NULL,
    errors              TEXT
);
```

---

## 10. SQLite Configuration

```sql
-- Applied at connection time
PRAGMA journal_mode = WAL;            -- Write-Ahead Logging for concurrent reads
PRAGMA foreign_keys = ON;             -- Enforce referential integrity
PRAGMA busy_timeout = 5000;           -- 5s busy wait instead of immediate error
```

---

## 11. Model Relationship Diagram

```
families ──1:N── family_members
family_members ──1:1── member_profiles
family_members ──1:N── auth_sessions
family_members ──1:N── health_metrics
family_members ──1:N── sickness_reports
family_members ──1:N── health_checkins
family_members ──1:N── food_log
family_members ──1:1── member_diet_profiles
family_members ──1:N── objectives
family_members ──1:N── scheduled_blocks
family_members ──1:N── objective_interactions
family_members ──1:N── episodic_memory
family_members ──1:N── long_term_memory
family_members ──1:N── notifications

expense_categories ──1:N── expense_records
expense_categories ──1:N── monthly_budgets
expense_records     ──N:1── family_members (optional)
monthly_budgets     ──N:1── family_members (optional)

food_categories ──1:N── food_items
food_items       ──1:N── food_log

skill_manifests ──1:N── skill_states

family_diet_config ──1:N── member_diet_profiles
```

---

## 12. Data Flow Notes

| Operation | Pattern |
|-----------|---------|
| Auth | PIN → argon2 verify → session cookie (httpOnly, secure) |
| Expense recording | Bill image → AI OCR → parse → insert expense_record |
| Health check-in | Agent → ask member → store response + mood |
| Diet analysis | Food log → aggregate nutrients → compare to targets → report |
| Objective tracking | Schedule block → mark complete → update progress_pct |
| Memory consolidation | Dream cycle: episodic → importance filter → long_term upsert |
| Skill loading | Manifest index → on_demand trigger → load full skill |
| Proactive triggers | Scheduler tick → evaluate skill triggers → execute matching skills |
| Notifications | Agent creates → INSERT notifications → frontend pools GET /api/v1/notifications |

---

*End of data models proposal. Ready for review and integration with judo's architecture and poke's API contracts.*
