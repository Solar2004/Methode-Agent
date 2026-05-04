CREATE TABLE IF NOT EXISTS notifications (
    id                TEXT PRIMARY KEY,
    member_id         TEXT REFERENCES family_members(id),
    title             TEXT NOT NULL,
    body              TEXT NOT NULL,
    notification_type TEXT NOT NULL,
    is_read           INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_notifications_member ON notifications(member_id);
CREATE INDEX IF NOT EXISTS idx_notifications_read ON notifications(is_read);
