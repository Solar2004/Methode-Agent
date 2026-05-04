CREATE TABLE IF NOT EXISTS food_categories (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS food_items (
    id            TEXT PRIMARY KEY,
    category_id   TEXT NOT NULL REFERENCES food_categories(id),
    name          TEXT NOT NULL,
    serving_size  TEXT NOT NULL,
    calories      REAL,
    protein_g     REAL,
    carbs_g       REAL,
    fat_g         REAL,
    fiber_g       REAL,
    vitamins      TEXT,
    is_active     INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_food_category ON food_items(category_id);

CREATE TABLE IF NOT EXISTS family_diet_config (
    id                  TEXT PRIMARY KEY,
    is_active           INTEGER NOT NULL DEFAULT 1,
    allows_fasting      INTEGER NOT NULL DEFAULT 0,
    fasting_meals_per_day INTEGER,
    fasting_hours       INTEGER,
    restrictions        TEXT,
    custom_notes        TEXT,
    proposed_by_agent   TEXT,
    proposed_at         TEXT,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS member_diet_profiles (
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

CREATE TABLE IF NOT EXISTS food_log (
    id            TEXT PRIMARY KEY,
    member_id     TEXT NOT NULL REFERENCES family_members(id),
    food_item_id  TEXT NOT NULL REFERENCES food_items(id),
    meal          TEXT NOT NULL,
    serving_count REAL NOT NULL DEFAULT 1,
    logged_at     TEXT NOT NULL,
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_foodlog_member ON food_log(member_id);
CREATE INDEX IF NOT EXISTS idx_foodlog_date ON food_log(logged_at);
