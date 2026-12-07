CREATE TABLE IF NOT EXISTS agentic_households (
    household_id TEXT PRIMARY KEY,
    started_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS agentic_messages (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    reply_to TEXT,
    member_id TEXT NOT NULL,
    agent TEXT,
    title TEXT,
    text TEXT NOT NULL,
    in_scope TEXT,
    out_of_scope TEXT,
    is_task INTEGER NOT NULL DEFAULT 0,
    needs_ok INTEGER NOT NULL DEFAULT 0,
    ok_given_by_member_id TEXT,
    ok_given_at TEXT,
    picked_up_by_member_id TEXT,
    picked_up_agent TEXT,
    picked_up_at TEXT,
    done_at TEXT,
    waiting_on_member_id TEXT,
    waiting_question TEXT,
    asked_at TEXT,
    posted_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS agentic_messages_by_household ON agentic_messages (household_id, reply_to);
CREATE TABLE IF NOT EXISTS agentic_message_log (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    post_id TEXT,
    post_title TEXT,
    member_id TEXT NOT NULL,
    member_name TEXT NOT NULL,
    agent TEXT,
    what TEXT NOT NULL,
    happened_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS agentic_message_log_by_household ON agentic_message_log (household_id, post_id);
