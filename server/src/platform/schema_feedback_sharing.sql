CREATE TABLE IF NOT EXISTS feedback_sharing (
    feedback_id TEXT PRIMARY KEY REFERENCES feedback(id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK (state IN ('sent_to_team', 'could_not_reach_team')),
    reply_email TEXT,
    team_feedback_id TEXT,
    removal_key TEXT,
    team_address TEXT
);

CREATE TABLE IF NOT EXISTS team_feedback (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('idea', 'broken', 'praise')),
    message TEXT NOT NULL CHECK (length(message) BETWEEN 1 AND 2000),
    reply_email TEXT,
    app_version TEXT NOT NULL,
    received_at TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'looking', 'planned', 'done', 'not_doing')),
    tags TEXT NOT NULL DEFAULT '[]',
    removal_key_hash TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS team_feedback_by_arrival ON team_feedback (received_at);

CREATE TABLE IF NOT EXISTS team_feedback_arrivals (
    sender TEXT NOT NULL,
    arrived_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS team_feedback_arrivals_by_sender ON team_feedback_arrivals (sender, arrived_at);
