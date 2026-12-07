CREATE TABLE IF NOT EXISTS agent_seats (
    household_id TEXT NOT NULL,
    seat TEXT NOT NULL,
    member_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    sealed_key TEXT NOT NULL,
    daily_limit_micro_dollars INTEGER NOT NULL,
    is_paused INTEGER NOT NULL DEFAULT 0,
    key_stopped_working INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL,
    PRIMARY KEY (household_id, seat)
);
CREATE TABLE IF NOT EXISTS agent_seat_spending (
    household_id TEXT NOT NULL,
    seat TEXT NOT NULL,
    day TEXT NOT NULL,
    spent_micro_dollars INTEGER NOT NULL DEFAULT 0,
    replies INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (household_id, seat, day)
);
CREATE TABLE IF NOT EXISTS agent_wakeups (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    seat TEXT NOT NULL,
    thread_id TEXT NOT NULL,
    reason TEXT NOT NULL,
    queued_at TEXT NOT NULL,
    started_at TEXT
);
CREATE INDEX IF NOT EXISTS agent_wakeups_waiting ON agent_wakeups (started_at, queued_at);
CREATE TABLE IF NOT EXISTS agent_seat_replies (
    message_id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    cost_micro_dollars INTEGER NOT NULL
);
