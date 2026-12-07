use libsql::{Connection, Row, params};

use super::model::{Guest, StoredTrip, Trip};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional};

fn stored_trip_from_row(row: &Row) -> HouseholdResult<StoredTrip> {
    let body: String = row.get(1)?;
    Ok(StoredTrip {
        household_id: row.get(0)?,
        trip: serde_json::from_str(&body)?,
    })
}

fn trip_from_row(row: &Row) -> HouseholdResult<Trip> {
    let body: String = row.get(0)?;
    Ok(serde_json::from_str(&body)?)
}

pub async fn save_trip(
    connection: &Connection,
    household_id: &str,
    trip: &Trip,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO trips (id, household_id, body) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET body = excluded.body WHERE trips.household_id = excluded.household_id",
            params![trip.id.as_str(), household_id, serde_json::to_string(trip)?],
        )
        .await?;
    Ok(())
}

pub async fn load_trip(
    connection: &Connection,
    trip_id: &str,
) -> HouseholdResult<Option<StoredTrip>> {
    fetch_optional(
        connection,
        "SELECT household_id, body FROM trips WHERE id = ?1",
        params![trip_id],
        stored_trip_from_row,
    )
    .await
}

pub async fn trips_of(connection: &Connection, household_id: &str) -> HouseholdResult<Vec<Trip>> {
    fetch_all(
        connection,
        "SELECT body FROM trips WHERE household_id = ?1 ORDER BY rowid",
        params![household_id],
        trip_from_row,
    )
    .await
}

pub async fn lock_everyone_out(
    connection: &Connection,
    trip_id: &str,
    locked_at: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE trip_guests SET left_at = ?2 WHERE trip_id = ?1 AND left_at IS NULL",
            params![trip_id, locked_at],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM trip_invites WHERE trip_id = ?1",
            params![trip_id],
        )
        .await?;
    Ok(())
}

fn guest_from_row(row: &Row) -> HouseholdResult<Guest> {
    let left_at: Option<String> = row.get(4)?;
    Ok(Guest {
        id: row.get(0)?,
        trip_id: row.get(1)?,
        name: row.get(2)?,
        colour: row.get(3)?,
        has_left: left_at.is_some(),
    })
}

const GUEST_COLUMNS: &str = "id, trip_id, name, colour, left_at";

pub async fn guests_on(connection: &Connection, trip_id: &str) -> HouseholdResult<Vec<Guest>> {
    fetch_all(
        connection,
        &format!(
            "SELECT {GUEST_COLUMNS} FROM trip_guests WHERE trip_id = ?1 ORDER BY joined_at, rowid"
        ),
        params![trip_id],
        guest_from_row,
    )
    .await
}

pub async fn guest_with_key(
    connection: &Connection,
    key_hash: &str,
) -> HouseholdResult<Option<Guest>> {
    fetch_optional(
        connection,
        &format!("SELECT {GUEST_COLUMNS} FROM trip_guests WHERE key_hash = ?1 AND left_at IS NULL"),
        params![key_hash],
        guest_from_row,
    )
    .await
}

pub struct NewGuestRow<'row> {
    pub id: &'row str,
    pub stored: &'row StoredTrip,
    pub name: &'row str,
    pub colour: &'row str,
    pub key_hash: &'row str,
    pub joined_at: &'row str,
}

pub async fn insert_guest(connection: &Connection, guest: NewGuestRow<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO trip_guests (id, trip_id, household_id, name, colour, key_hash, joined_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                guest.id,
                guest.stored.trip.id.as_str(),
                guest.stored.household_id.as_str(),
                guest.name,
                guest.colour,
                guest.key_hash,
                guest.joined_at
            ],
        )
        .await?;
    Ok(())
}

pub async fn guest_leaves(
    connection: &Connection,
    trip_id: &str,
    guest_id: &str,
    now: &str,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE trip_guests SET left_at = ?3, key_hash = 'left:' || id WHERE id = ?1 AND trip_id = ?2 AND left_at IS NULL",
            params![guest_id, trip_id, now],
        )
        .await?;
    Ok(changed > 0)
}

pub async fn replace_guest_key(
    connection: &Connection,
    guest_id: &str,
    key_hash: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE trip_guests SET key_hash = ?2 WHERE id = ?1 AND left_at IS NULL",
            params![guest_id, key_hash],
        )
        .await?;
    Ok(())
}
