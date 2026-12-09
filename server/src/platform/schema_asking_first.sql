CREATE TABLE IF NOT EXISTS agent_asks (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    agent TEXT,
    kind TEXT NOT NULL,
    details_fingerprint TEXT NOT NULL,
    to_do TEXT NOT NULL,
    words TEXT NOT NULL,
    cannot_be_undone INTEGER NOT NULL DEFAULT 0,
    asked_at TEXT NOT NULL,
    answer TEXT,
    answered_at TEXT,
    used_at TEXT
);
CREATE INDEX IF NOT EXISTS agent_asks_by_member ON agent_asks (household_id, member_id, asked_at);
