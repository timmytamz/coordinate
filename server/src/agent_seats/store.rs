use chrono::{NaiveDate, NaiveDateTime};
use libsql::{Connection, Row, params};

use super::model::{DaySpending, SeatName, StoredSeat, WakeReason, Wakeup};
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, fetch_optional, stored_time, time_column};

const SEAT_COLUMNS: &str = "SELECT seats.household_id, seats.seat, seats.member_id, members.name, seats.provider, seats.model, seats.sealed_key, seats.daily_limit_micro_dollars, seats.is_paused, seats.key_stopped_working, seats.added_at FROM agent_seats AS seats JOIN members ON members.id = seats.member_id";

pub(super) fn as_text<T: serde::Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub(super) fn from_text<T: serde::de::DeserializeOwned>(text: String) -> HouseholdResult<T> {
    Ok(serde_json::from_value(serde_json::Value::String(text))?)
}

fn seat_from_row(row: &Row) -> HouseholdResult<StoredSeat> {
    Ok(StoredSeat {
        household_id: row.get(0)?,
        seat: from_text(row.get(1)?)?,
        member_id: row.get(2)?,
        member_name: row.get(3)?,
        provider: from_text(row.get(4)?)?,
        model: row.get(5)?,
        sealed_key: row.get(6)?,
        daily_limit_micro_dollars: row.get(7)?,
        is_paused: row.get::<i64>(8)? == 1,
        key_stopped_working: row.get::<i64>(9)? == 1,
        added_at: time_column(row, 10)?,
    })
}

pub async fn save_seat(connection: &Connection, seat: &StoredSeat) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_seats (household_id, seat, member_id, provider, model, sealed_key, daily_limit_micro_dollars, is_paused, key_stopped_working, added_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) ON CONFLICT (household_id, seat) DO UPDATE SET \
             member_id = ?3, provider = ?4, model = ?5, sealed_key = ?6, daily_limit_micro_dollars = ?7, is_paused = ?8, key_stopped_working = ?9, added_at = ?10",
            params![
                seat.household_id.as_str(),
                as_text(seat.seat),
                seat.member_id.as_str(),
                as_text(seat.provider),
                seat.model.as_str(),
                seat.sealed_key.as_str(),
                seat.daily_limit_micro_dollars,
                i64::from(seat.is_paused),
                i64::from(seat.key_stopped_working),
                stored_time(seat.added_at)
            ],
        )
        .await?;
    Ok(())
}

pub async fn seats_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<StoredSeat>> {
    fetch_all(
        connection,
        &format!("{SEAT_COLUMNS} WHERE seats.household_id = ?1 ORDER BY seats.seat"),
        params![household_id],
        seat_from_row,
    )
    .await
}

pub async fn seat_named(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
) -> HouseholdResult<Option<StoredSeat>> {
    fetch_optional(
        connection,
        &format!("{SEAT_COLUMNS} WHERE seats.household_id = ?1 AND seats.seat = ?2"),
        params![household_id, as_text(seat)],
        seat_from_row,
    )
    .await
}

pub async fn forget_seat(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agent_seats WHERE household_id = ?1 AND seat = ?2",
            params![household_id, as_text(seat)],
        )
        .await?;
    Ok(())
}

fn spending_from_row(row: &Row) -> HouseholdResult<DaySpending> {
    Ok(DaySpending {
        spent_micro_dollars: row.get(0)?,
        replies: row.get(1)?,
    })
}

pub async fn spending_on(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    day: NaiveDate,
) -> HouseholdResult<DaySpending> {
    Ok(fetch_optional(
        connection,
        "SELECT spent_micro_dollars, replies FROM agent_seat_spending WHERE household_id = ?1 AND seat = ?2 AND day = ?3",
        params![household_id, as_text(seat), day.to_string()],
        spending_from_row,
    )
    .await?
    .unwrap_or_default())
}

pub async fn add_spending(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    day: NaiveDate,
    micro_dollars: i64,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_seat_spending (household_id, seat, day, spent_micro_dollars, replies) VALUES (?1, ?2, ?3, ?4, 1) \
             ON CONFLICT (household_id, seat, day) DO UPDATE SET spent_micro_dollars = spent_micro_dollars + ?4, replies = replies + 1",
            params![household_id, as_text(seat), day.to_string(), micro_dollars],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM agent_seat_spending WHERE household_id = ?1 AND day < ?2",
            params![household_id, (day - chrono::Duration::days(7)).to_string()],
        )
        .await?;
    Ok(())
}

pub async fn note_reply_cost(
    connection: &Connection,
    household_id: &str,
    message_id: &str,
    micro_dollars: i64,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR REPLACE INTO agent_seat_replies (message_id, household_id, cost_micro_dollars) VALUES (?1, ?2, ?3)",
            params![message_id, household_id, micro_dollars],
        )
        .await?;
    Ok(())
}

pub async fn queue_wakeup(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    thread_id: &str,
    reason: WakeReason,
    queued_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_wakeups (id, household_id, seat, thread_id, reason, queued_at) \
             SELECT ?1, ?2, ?3, ?4, ?5, ?6 WHERE NOT EXISTS \
             (SELECT 1 FROM agent_wakeups WHERE household_id = ?2 AND seat = ?3 AND thread_id = ?4 AND started_at IS NULL)",
            params![new_id(), household_id, as_text(seat), thread_id, as_text(reason), stored_time(queued_at)],
        )
        .await?;
    Ok(())
}

fn wakeup_from_row(row: &Row) -> HouseholdResult<Wakeup> {
    Ok(Wakeup {
        id: row.get(0)?,
        household_id: row.get(1)?,
        seat: from_text(row.get(2)?)?,
        thread_id: row.get(3)?,
        reason: from_text(row.get(4)?)?,
    })
}

pub async fn claim_next_wakeup(
    connection: &Connection,
    now: NaiveDateTime,
) -> HouseholdResult<Option<Wakeup>> {
    fetch_optional(
        connection,
        "UPDATE agent_wakeups SET started_at = ?1 WHERE id = \
         (SELECT id FROM agent_wakeups WHERE started_at IS NULL ORDER BY queued_at, seat LIMIT 1) \
         RETURNING id, household_id, seat, thread_id, reason",
        params![stored_time(now)],
        wakeup_from_row,
    )
    .await
}

pub async fn finish_wakeup(connection: &Connection, wakeup_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agent_wakeups WHERE id = ?1",
            params![wakeup_id],
        )
        .await?;
    Ok(())
}

pub async fn drop_stuck_wakeups(
    connection: &Connection,
    started_before: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agent_wakeups WHERE started_at IS NOT NULL AND started_at < ?1",
            params![stored_time(started_before)],
        )
        .await?;
    Ok(())
}

pub(super) fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn seats_replying_in(
    connection: &Connection,
    household_id: &str,
    thread_id: &str,
) -> HouseholdResult<Vec<String>> {
    fetch_all(
        connection,
        "SELECT DISTINCT seat FROM agent_wakeups WHERE household_id = ?1 AND thread_id = ?2 ORDER BY seat",
        params![household_id, thread_id],
        text_from_row,
    )
    .await
}
