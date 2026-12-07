use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::SeatName;
use super::plan_model::{AgentsRunOn, StoredPlan};
use super::store::{as_text, from_text, text_from_row};
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, fetch_optional, stored_time, time_column};

const PLAN_COLUMNS: &str = "SELECT plans.household_id, plans.seat, plans.member_id, members.name, plans.way, plans.address, plans.sealed_secret, plans.stopped_working, plans.added_at FROM agent_plans AS plans JOIN members ON members.id = plans.member_id";

fn plan_from_row(row: &Row) -> HouseholdResult<StoredPlan> {
    Ok(StoredPlan {
        household_id: row.get(0)?,
        seat: from_text(row.get(1)?)?,
        member_id: row.get(2)?,
        member_name: row.get(3)?,
        way: from_text(row.get(4)?)?,
        address: row.get(5)?,
        sealed_secret: row.get(6)?,
        stopped_working: row.get::<i64>(7)? == 1,
        added_at: time_column(row, 8)?,
    })
}

pub async fn save_plan(connection: &Connection, plan: &StoredPlan) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_plans (household_id, seat, member_id, way, address, sealed_secret, stopped_working, added_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ON CONFLICT (household_id, seat) DO UPDATE SET \
             member_id = ?3, way = ?4, address = ?5, sealed_secret = ?6, stopped_working = ?7, added_at = ?8",
            params![
                plan.household_id.as_str(),
                as_text(plan.seat),
                plan.member_id.as_str(),
                as_text(plan.way),
                plan.address.as_str(),
                plan.sealed_secret.as_str(),
                i64::from(plan.stopped_working),
                stored_time(plan.added_at)
            ],
        )
        .await?;
    Ok(())
}

pub async fn plans_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<StoredPlan>> {
    fetch_all(
        connection,
        &format!("{PLAN_COLUMNS} WHERE plans.household_id = ?1 ORDER BY plans.seat"),
        params![household_id],
        plan_from_row,
    )
    .await
}

pub async fn plan_named(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
) -> HouseholdResult<Option<StoredPlan>> {
    fetch_optional(
        connection,
        &format!("{PLAN_COLUMNS} WHERE plans.household_id = ?1 AND plans.seat = ?2"),
        params![household_id, as_text(seat)],
        plan_from_row,
    )
    .await
}

pub async fn forget_plan(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agent_plans WHERE household_id = ?1 AND seat = ?2",
            params![household_id, as_text(seat)],
        )
        .await?;
    Ok(())
}

pub async fn choose_runs_on(
    connection: &Connection,
    household_id: &str,
    thread_id: &str,
    runs_on: AgentsRunOn,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_thread_runs (thread_id, household_id, runs_on) VALUES (?1, ?2, ?3) \
             ON CONFLICT (thread_id) DO UPDATE SET runs_on = ?3",
            params![thread_id, household_id, as_text(runs_on)],
        )
        .await?;
    Ok(())
}

pub async fn chosen_runs_on(
    connection: &Connection,
    household_id: &str,
    thread_id: &str,
) -> HouseholdResult<Option<AgentsRunOn>> {
    let chosen = fetch_optional(
        connection,
        "SELECT runs_on FROM agent_thread_runs WHERE household_id = ?1 AND thread_id = ?2",
        params![household_id, thread_id],
        text_from_row,
    )
    .await?;
    chosen.map(from_text).transpose()
}

pub async fn note_plan_wake(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    thread_id: &str,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_plan_wakes (id, household_id, seat, thread_id, woken_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![new_id(), household_id, as_text(seat), thread_id, stored_time(now)],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM agent_plan_wakes WHERE household_id = ?1 AND woken_at < ?2",
            params![household_id, stored_time(now - chrono::Duration::days(1))],
        )
        .await?;
    Ok(())
}

fn count_from_row(row: &Row) -> HouseholdResult<i64> {
    Ok(row.get(0)?)
}

pub async fn plan_wakes_since(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    Ok(fetch_optional(
        connection,
        "SELECT COUNT(*) FROM agent_plan_wakes WHERE household_id = ?1 AND seat = ?2 AND woken_at >= ?3",
        params![household_id, as_text(seat), stored_time(since)],
        count_from_row,
    )
    .await?
    .unwrap_or_default())
}

pub async fn mark_plan_wakes_answered(
    connection: &Connection,
    household_id: &str,
    seat: SeatName,
    thread_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agent_plan_wakes SET is_answered = 1 WHERE household_id = ?1 AND seat = ?2 AND thread_id = ?3",
            params![household_id, as_text(seat), thread_id],
        )
        .await?;
    Ok(())
}

pub async fn seats_on_their_way(
    connection: &Connection,
    household_id: &str,
    thread_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<String>> {
    let seats = fetch_all(
        connection,
        "SELECT DISTINCT seat FROM agent_plan_wakes WHERE household_id = ?1 AND thread_id = ?2 AND is_answered = 0 AND woken_at >= ?3 ORDER BY seat",
        params![household_id, thread_id, stored_time(since)],
        text_from_row,
    )
    .await?;
    seats
        .into_iter()
        .map(|seat| {
            from_text::<SeatName>(seat).map(|seat| super::prices::agent_name(seat).to_string())
        })
        .collect()
}
