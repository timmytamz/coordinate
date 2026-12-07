CREATE TABLE IF NOT EXISTS trips (
    id TEXT PRIMARY KEY,
    household_id TEXT NOT NULL,
    body TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS trips_by_household ON trips (household_id);
CREATE TABLE IF NOT EXISTS trip_guests (
    id TEXT PRIMARY KEY,
    trip_id TEXT NOT NULL,
    household_id TEXT NOT NULL,
    name TEXT NOT NULL,
    colour TEXT NOT NULL,
    key_hash TEXT NOT NULL UNIQUE,
    joined_at TEXT NOT NULL,
    left_at TEXT
);
CREATE INDEX IF NOT EXISTS trip_guests_by_trip ON trip_guests (trip_id);
CREATE TABLE IF NOT EXISTS trip_invites (
    token_hash TEXT PRIMARY KEY,
    trip_id TEXT NOT NULL UNIQUE,
    household_id TEXT NOT NULL,
    invited_by TEXT NOT NULL
);
