CREATE TABLE IF NOT EXISTS episodic_memory (
    id          TEXT PRIMARY KEY,
    member_id   TEXT REFERENCES family_members(id),
    event_type  TEXT NOT NULL,
    content     TEXT NOT NULL,
    context     TEXT,
    importance  REAL NOT NULL DEFAULT 0.5,
    expires_at  TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_episodic_member ON episodic_memory(member_id);
CREATE INDEX IF NOT EXISTS idx_episodic_expires ON episodic_memory(expires_at);
CREATE INDEX IF NOT EXISTS idx_episodic_type ON episodic_memory(event_type);

CREATE VIRTUAL TABLE IF NOT EXISTS episodic_memory_fts USING fts5(
    content, event_type UNINDEXED,
    content='episodic_memory', content_rowid='rowid'
);

CREATE TRIGGER IF NOT EXISTS episodic_memory_ai AFTER INSERT ON episodic_memory BEGIN
    INSERT INTO episodic_memory_fts(rowid, content, event_type)
    VALUES (new.rowid, new.content, new.event_type);
END;

CREATE TRIGGER IF NOT EXISTS episodic_memory_ad AFTER DELETE ON episodic_memory BEGIN
    INSERT INTO episodic_memory_fts(episodic_memory_fts, rowid, content, event_type)
    VALUES ('delete', old.rowid, old.content, old.event_type);
END;

CREATE TRIGGER IF NOT EXISTS episodic_memory_au AFTER UPDATE ON episodic_memory BEGIN
    INSERT INTO episodic_memory_fts(episodic_memory_fts, rowid, content, event_type)
    VALUES ('delete', old.rowid, old.content, old.event_type);
    INSERT INTO episodic_memory_fts(rowid, content, event_type)
    VALUES (new.rowid, new.content, new.event_type);
END;

CREATE TABLE IF NOT EXISTS long_term_memory (
    id              TEXT PRIMARY KEY,
    member_id       TEXT REFERENCES family_members(id),
    scope           TEXT NOT NULL DEFAULT 'family',
    topic_key       TEXT NOT NULL,
    memory_type     TEXT NOT NULL,
    content         TEXT NOT NULL,
    source_episodes TEXT NOT NULL DEFAULT '[]',
    confidence      REAL NOT NULL DEFAULT 1.0,
    revision        INTEGER NOT NULL DEFAULT 1,
    embedding       BLOB,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_ltm_topic ON long_term_memory(topic_key);
CREATE INDEX IF NOT EXISTS idx_ltm_member ON long_term_memory(member_id);
CREATE INDEX IF NOT EXISTS idx_ltm_type ON long_term_memory(memory_type);

CREATE VIRTUAL TABLE IF NOT EXISTS long_term_memory_fts USING fts5(
    content, topic_key, memory_type UNINDEXED
);

CREATE TABLE IF NOT EXISTS dream_cycle_logs (
    id                  TEXT PRIMARY KEY,
    run_at              TEXT NOT NULL DEFAULT (datetime('now')),
    episodic_processed  INTEGER NOT NULL DEFAULT 0,
    long_term_created   INTEGER NOT NULL DEFAULT 0,
    episodic_pruned     INTEGER NOT NULL DEFAULT 0,
    duration_ms         INTEGER NOT NULL DEFAULT 0,
    status              TEXT NOT NULL,
    errors              TEXT
);
