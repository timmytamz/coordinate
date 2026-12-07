use libsql::{Connection, Row, params};

use super::model::{HistoryEntry, LogEntry};
use super::rules::author_label;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, stored_time, time_column};

const NEWEST_LOG_ENTRIES: i64 = 200;

fn entry_from_row(row: &Row) -> HouseholdResult<HistoryEntry> {
    let member_name: String = row.get(0)?;
    let agent: Option<String> = row.get(1)?;
    Ok(HistoryEntry {
        who: match agent {
            Some(agent) => format!("{agent} for {member_name}"),
            None => member_name,
        },
        what: row.get(2)?,
        post_id: row.get(3)?,
        post_title: row.get(4)?,
        at: time_column(row, 5)?,
    })
}

pub async fn write_log_entry(connection: &Connection, entry: LogEntry<'_>) -> HouseholdResult<()> {
    let who = author_label(entry.who);
    let what = format!("{who} {}", entry.what);
    connection
        .execute(
            "INSERT INTO agentic_message_log (id, household_id, post_id, post_title, member_id, member_name, agent, what, happened_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                new_id(),
                entry.household_id,
                entry.post_id,
                entry.post_title,
                entry.who.member_id.as_str(),
                entry.who.member_name.as_str(),
                entry.who.agent.as_deref(),
                what,
                stored_time(entry.at)
            ],
        )
        .await?;
    Ok(())
}

const LOG_COLUMNS: &str =
    "SELECT member_name, agent, what, post_id, post_title, happened_at FROM agentic_message_log";

pub async fn thread_log(
    connection: &Connection,
    household_id: &str,
    post_id: &str,
) -> HouseholdResult<Vec<HistoryEntry>> {
    fetch_all(
        connection,
        &format!(
            "{LOG_COLUMNS} WHERE household_id = ?1 AND post_id = ?2 ORDER BY happened_at, rowid"
        ),
        params![household_id, post_id],
        entry_from_row,
    )
    .await
}

pub async fn household_log(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<HistoryEntry>> {
    fetch_all(
        connection,
        &format!(
            "{LOG_COLUMNS} WHERE household_id = ?1 ORDER BY happened_at DESC, rowid DESC LIMIT ?2"
        ),
        params![household_id, NEWEST_LOG_ENTRIES],
        entry_from_row,
    )
    .await
}

pub async fn forget_log_before(
    connection: &Connection,
    household_id: &str,
    cutoff: chrono::NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agentic_message_log WHERE household_id = ?1 AND happened_at < ?2 AND (post_id IS NULL OR post_id NOT IN (SELECT id FROM agentic_messages WHERE household_id = ?1))",
            params![household_id, stored_time(cutoff)],
        )
        .await?;
    Ok(())
}
