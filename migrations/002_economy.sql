CREATE TABLE IF NOT EXISTS expense_categories (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    expense_type TEXT NOT NULL,
    is_global   INTEGER NOT NULL DEFAULT 1,
    icon        TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS expense_records (
    id              TEXT PRIMARY KEY,
    category_id     TEXT NOT NULL REFERENCES expense_categories(id),
    member_id       TEXT REFERENCES family_members(id),
    amount          REAL NOT NULL,
    currency        TEXT NOT NULL DEFAULT 'BRL',
    description     TEXT NOT NULL,
    recorded_at     TEXT NOT NULL,
    is_recurring    INTEGER NOT NULL DEFAULT 0,
    recurring_period TEXT,
    bill_image_path TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_expenses_member ON expense_records(member_id);
CREATE INDEX IF NOT EXISTS idx_expenses_date ON expense_records(recorded_at);
CREATE INDEX IF NOT EXISTS idx_expenses_category ON expense_records(category_id);

CREATE TABLE IF NOT EXISTS monthly_budgets (
    id              TEXT PRIMARY KEY,
    category_id     TEXT NOT NULL REFERENCES expense_categories(id),
    member_id       TEXT REFERENCES family_members(id),
    year            INTEGER NOT NULL,
    month           INTEGER NOT NULL,
    planned_amount  REAL NOT NULL,
    actual_amount   REAL NOT NULL DEFAULT 0,
    notes           TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(category_id, member_id, year, month)
);

CREATE VIRTUAL TABLE IF NOT EXISTS expense_records_fts USING fts5(
    description, category_name UNINDEXED,
    content='expense_records', content_rowid='rowid'
);
