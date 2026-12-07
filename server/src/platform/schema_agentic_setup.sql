CREATE TABLE IF NOT EXISTS agentic_setup_choices (
    household_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    choice TEXT NOT NULL,
    chosen_at TEXT NOT NULL,
    PRIMARY KEY (household_id, member_id, choice)
);
