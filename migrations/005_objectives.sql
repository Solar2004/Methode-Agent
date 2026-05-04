CREATE TABLE IF NOT EXISTS objectives (
    id            TEXT PRIMARY KEY,
    member_id     TEXT NOT NULL REFERENCES family_members(id),
    title         TEXT NOT NULL,
    description   TEXT,
    category      TEXT NOT NULL,
    priority      INTEGER NOT NULL DEFAULT 3,
    target_date   TEXT,
    status        TEXT NOT NULL DEFAULT 'active',
    progress_pct  REAL NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_objectives_member ON objectives(member_id);
CREATE INDEX IF NOT EXISTS idx_objectives_status ON objectives(status);

CREATE TABLE IF NOT EXISTS objective_status_log (
    id            TEXT PRIMARY KEY,
    objective_id  TEXT NOT NULL REFERENCES objectives(id),
    status        TEXT NOT NULL,
    note          TEXT,
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_statuslog_objective ON objective_status_log(objective_id);

CREATE TABLE IF NOT EXISTS scheduled_blocks (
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
CREATE INDEX IF NOT EXISTS idx_schedules_member ON scheduled_blocks(member_id);
CREATE INDEX IF NOT EXISTS idx_schedules_date ON scheduled_blocks(date);

CREATE TABLE IF NOT EXISTS objective_interactions (
    id                TEXT PRIMARY KEY,
    member_id         TEXT NOT NULL REFERENCES family_members(id),
    objective_id      TEXT REFERENCES objectives(id),
    interaction_type  TEXT NOT NULL,
    agent_message     TEXT NOT NULL,
    member_feedback   TEXT,
    duration_minutes  INTEGER,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_interactions_member ON objective_interactions(member_id);
