CREATE TABLE IF NOT EXISTS ai_links (
    member_id TEXT PRIMARY KEY REFERENCES members(id) ON DELETE CASCADE,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    sealed_key TEXT NOT NULL,
    address TEXT,
    linked_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS openrouter_sign_ins (
    member_id TEXT PRIMARY KEY REFERENCES members(id) ON DELETE CASCADE,
    verifier TEXT NOT NULL,
    started_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS talk_chats (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    last_said_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS talk_chats_by_member ON talk_chats (member_id, last_said_at);
CREATE TABLE IF NOT EXISTS talk_lines (
    id TEXT PRIMARY KEY,
    chat_id TEXT NOT NULL REFERENCES talk_chats(id) ON DELETE CASCADE,
    speaker TEXT NOT NULL CHECK (speaker IN ('person', 'ai')),
    text TEXT NOT NULL,
    changes TEXT NOT NULL,
    waiting_change TEXT,
    said_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS talk_lines_by_chat ON talk_lines (chat_id);
CREATE TABLE IF NOT EXISTS talk_waiting_changes (
    id TEXT PRIMARY KEY,
    member_id TEXT NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    tool_name TEXT NOT NULL,
    arguments TEXT NOT NULL,
    ai_name TEXT NOT NULL,
    made_at TEXT NOT NULL
);
