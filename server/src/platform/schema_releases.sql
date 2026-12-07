CREATE TABLE IF NOT EXISTS product_versions (
    product TEXT PRIMARY KEY,
    version TEXT NOT NULL,
    noted_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS update_notices (
    announcement TEXT NOT NULL,
    member_id TEXT NOT NULL,
    sent_at TEXT NOT NULL,
    reached TEXT NOT NULL,
    PRIMARY KEY (announcement, member_id)
);
