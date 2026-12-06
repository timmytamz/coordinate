use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{ChatLine, ChatSummary, Speaker};
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_all, fetch_optional, stored_time, time_column};

fn speaker_text(speaker: Speaker) -> &'static str {
    match speaker {
        Speaker::Person => "person",
        Speaker::Ai => "ai",
    }
}

fn summary_from_row(row: &Row) -> HouseholdResult<ChatSummary> {
    Ok(ChatSummary {
        id: row.get(0)?,
        title: row.get(1)?,
        last_said_at: time_column(row, 2)?,
    })
}

fn line_from_row(row: &Row) -> HouseholdResult<ChatLine> {
    let speaker: String = row.get(0)?;
    let waiting: Option<String> = row.get(3)?;
    Ok(ChatLine {
        speaker: if speaker == "ai" {
            Speaker::Ai
        } else {
            Speaker::Person
        },
        text: row.get(1)?,
        changes: serde_json::from_str(&row.get::<String>(2)?)?,
        waiting_change: waiting
            .map(|text| serde_json::from_str(&text))
            .transpose()?,
        said_at: time_column(row, 4)?,
    })
}

pub async fn start_chat(
    connection: &Connection,
    member_id: &str,
    title: &str,
    now: NaiveDateTime,
) -> HouseholdResult<String> {
    let id = new_id();
    connection
        .execute(
            "INSERT INTO talk_chats (id, member_id, title, last_said_at) VALUES (?1, ?2, ?3, ?4)",
            params![id.as_str(), member_id, title, stored_time(now)],
        )
        .await?;
    Ok(id)
}

pub async fn chat_summary(
    connection: &Connection,
    member_id: &str,
    chat_id: &str,
) -> HouseholdResult<Option<ChatSummary>> {
    fetch_optional(
        connection,
        "SELECT id, title, last_said_at FROM talk_chats WHERE id = ?1 AND member_id = ?2",
        params![chat_id, member_id],
        summary_from_row,
    )
    .await
}

pub async fn chats_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Vec<ChatSummary>> {
    fetch_all(
        connection,
        "SELECT id, title, last_said_at FROM talk_chats WHERE member_id = ?1 ORDER BY last_said_at DESC, rowid DESC",
        params![member_id],
        summary_from_row,
    )
    .await
}

pub async fn lines_of(connection: &Connection, chat_id: &str) -> HouseholdResult<Vec<ChatLine>> {
    fetch_all(
        connection,
        "SELECT speaker, text, changes, waiting_change, said_at FROM talk_lines WHERE chat_id = ?1 ORDER BY rowid",
        params![chat_id],
        line_from_row,
    )
    .await
}

pub async fn add_line(
    connection: &Connection,
    chat_id: &str,
    line: &ChatLine,
) -> HouseholdResult<()> {
    let waiting = line
        .waiting_change
        .as_ref()
        .map(serde_json::to_string)
        .transpose()?;
    connection.execute(
        "INSERT INTO talk_lines (id, chat_id, speaker, text, changes, waiting_change, said_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![new_id(), chat_id, speaker_text(line.speaker), line.text.as_str(), serde_json::to_string(&line.changes)?, waiting, stored_time(line.said_at)],
    ).await?;
    connection
        .execute(
            "UPDATE talk_chats SET last_said_at = ?2 WHERE id = ?1",
            params![chat_id, stored_time(line.said_at)],
        )
        .await?;
    Ok(())
}

pub async fn forget_chats(connection: &Connection, member_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM talk_waiting_changes WHERE member_id = ?1",
            params![member_id],
        )
        .await?;
    connection
        .execute("DELETE FROM talk_lines WHERE chat_id IN (SELECT id FROM talk_chats WHERE member_id = ?1)", params![member_id])
        .await?;
    connection
        .execute(
            "DELETE FROM talk_chats WHERE member_id = ?1",
            params![member_id],
        )
        .await?;
    Ok(())
}

pub async fn forget_chats_before(
    connection: &Connection,
    oldest_kept: NaiveDateTime,
) -> HouseholdResult<()> {
    let cutoff = stored_time(oldest_kept);
    connection
        .execute("DELETE FROM talk_lines WHERE chat_id IN (SELECT id FROM talk_chats WHERE last_said_at < ?1)", params![cutoff.as_str()])
        .await?;
    connection
        .execute(
            "DELETE FROM talk_chats WHERE last_said_at < ?1",
            params![cutoff.as_str()],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM talk_waiting_changes WHERE made_at < ?1",
            params![cutoff.as_str()],
        )
        .await?;
    Ok(())
}
