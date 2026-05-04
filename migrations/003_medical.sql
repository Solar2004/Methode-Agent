CREATE TABLE IF NOT EXISTS health_metrics (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    recorded_at     TEXT NOT NULL,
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
CREATE INDEX IF NOT EXISTS idx_health_member ON health_metrics(member_id);
CREATE INDEX IF NOT EXISTS idx_health_date ON health_metrics(recorded_at);

CREATE TABLE IF NOT EXISTS sickness_reports (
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
CREATE INDEX IF NOT EXISTS idx_sickness_member ON sickness_reports(member_id);

CREATE TABLE IF NOT EXISTS health_checkins (
    id              TEXT PRIMARY KEY,
    member_id       TEXT NOT NULL REFERENCES family_members(id),
    agent_message   TEXT NOT NULL,
    member_response TEXT,
    mood            TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_checkins_member ON health_checkins(member_id);
