CREATE TABLE IF NOT EXISTS skill_manifests (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL UNIQUE,
    version             TEXT NOT NULL DEFAULT '1.0.0',
    description         TEXT NOT NULL,
    body                TEXT,
    ref_files           TEXT NOT NULL DEFAULT '[]',
    trigger_phrases     TEXT NOT NULL DEFAULT '[]',
    load_level          TEXT NOT NULL DEFAULT 'index',
    requires_confirmation INTEGER NOT NULL DEFAULT 0,
    triggers            TEXT NOT NULL DEFAULT '[]',
    permissions         TEXT NOT NULL DEFAULT '[]',
    dependencies        TEXT NOT NULL DEFAULT '[]',
    created_by          TEXT NOT NULL DEFAULT 'built-in',
    is_enabled          INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS skill_states (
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
CREATE INDEX IF NOT EXISTS idx_skillstates_skill ON skill_states(skill_id);
