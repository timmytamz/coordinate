CREATE TABLE IF NOT EXISTS two_step (
    account_id TEXT PRIMARY KEY,
    sealed_key TEXT,
    waiting_key TEXT,
    last_used_step INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS backup_codes (
    account_id TEXT NOT NULL,
    code_hash TEXT NOT NULL,
    PRIMARY KEY (account_id, code_hash)
);
CREATE TABLE IF NOT EXISTS sign_ins_waiting_for_a_code (
    token_hash TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    device TEXT NOT NULL,
    expires_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS security_activity (
    account_id TEXT NOT NULL,
    what TEXT NOT NULL,
    device TEXT NOT NULL,
    happened_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS security_activity_by_account ON security_activity (account_id, happened_at);
