CREATE TABLE IF NOT EXISTS study_plans (
    id            TEXT PRIMARY KEY,
    member_id     TEXT NOT NULL REFERENCES family_members(id),
    subject       TEXT NOT NULL,
    goal          TEXT NOT NULL,
    duration_weeks INTEGER NOT NULL DEFAULT 4,
    progress      REAL NOT NULL DEFAULT 0.0,
    created_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_study_member ON study_plans(member_id);

CREATE TABLE IF NOT EXISTS study_lessons (
    id            TEXT PRIMARY KEY,
    plan_id       TEXT NOT NULL REFERENCES study_plans(id),
    title         TEXT NOT NULL,
    content       TEXT NOT NULL,
    lesson_order  INTEGER NOT NULL DEFAULT 0,
    delivered     INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_lessons_plan ON study_lessons(plan_id);
