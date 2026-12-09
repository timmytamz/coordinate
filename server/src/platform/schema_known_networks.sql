CREATE TABLE IF NOT EXISTS known_sign_in_networks (
    email_and_network_key TEXT PRIMARY KEY,
    last_used_at TEXT NOT NULL
);
