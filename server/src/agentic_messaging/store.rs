use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{Author, NewMessage, StoredMessage, WaitingOn};
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{
    count_of, fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const MESSAGE_COLUMNS: &str = "SELECT messages.id, messages.reply_to, messages.member_id, author.name, messages.agent, messages.title, messages.text, messages.in_scope, messages.out_of_scope, messages.is_task, messages.needs_ok, ok_giver.name, messages.ok_given_at, messages.picked_up_by_member_id, picker.name, messages.picked_up_agent, messages.picked_up_at, messages.done_at, messages.posted_at, messages.waiting_on_member_id, waiting.name, messages.waiting_question, messages.asked_at, seat_reply.cost_micro_dollars FROM agentic_messages AS messages JOIN members AS author ON author.id = messages.member_id LEFT JOIN members AS ok_giver ON ok_giver.id = messages.ok_given_by_member_id LEFT JOIN members AS picker ON picker.id = messages.picked_up_by_member_id LEFT JOIN members AS waiting ON waiting.id = messages.waiting_on_member_id LEFT JOIN agent_seat_replies AS seat_reply ON seat_reply.message_id = messages.id";

fn picker_from_row(row: &Row) -> HouseholdResult<Option<Author>> {
    let member_id: Option<String> = row.get(13)?;
    Ok(match member_id {
        Some(member_id) => Some(Author {
            member_id,
            member_name: row.get::<Option<String>>(14)?.unwrap_or_default(),
            agent: row.get(15)?,
        }),
        None => None,
    })
}

fn waiting_from_row(row: &Row) -> HouseholdResult<Option<WaitingOn>> {
    let member_id: Option<String> = row.get(19)?;
    let asked_at = optional_time_column(row, 22)?;
    Ok(match (member_id, asked_at) {
        (Some(member_id), Some(asked_at)) => Some(WaitingOn {
            member_id,
            person: row.get::<Option<String>>(20)?.unwrap_or_default(),
            question: row.get::<Option<String>>(21)?.unwrap_or_default(),
            asked_at,
        }),
        _ => None,
    })
}

fn message_from_row(row: &Row) -> HouseholdResult<StoredMessage> {
    Ok(StoredMessage {
        id: row.get(0)?,
        reply_to: row.get(1)?,
        author: Author {
            member_id: row.get(2)?,
            member_name: row.get(3)?,
            agent: row.get(4)?,
        },
        title: row.get(5)?,
        text: row.get(6)?,
        in_scope: row.get(7)?,
        out_of_scope: row.get(8)?,
        is_task: row.get::<i64>(9)? == 1,
        needs_ok: row.get::<i64>(10)? == 1,
        ok_given_by: row.get(11)?,
        ok_given_at: optional_time_column(row, 12)?,
        picked_up_by: picker_from_row(row)?,
        picked_up_at: optional_time_column(row, 16)?,
        done_at: optional_time_column(row, 17)?,
        posted_at: time_column(row, 18)?,
        waiting_on: waiting_from_row(row)?,
        run_cost_micro_dollars: row.get(23)?,
    })
}

pub async fn insert_message(
    connection: &Connection,
    message: NewMessage<'_>,
) -> HouseholdResult<String> {
    let id = new_id();
    connection
        .execute(
            "INSERT INTO agentic_messages (id, household_id, reply_to, member_id, agent, title, text, in_scope, out_of_scope, is_task, needs_ok, posted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                id.as_str(),
                message.household_id,
                message.reply_to,
                message.author.member_id.as_str(),
                message.author.agent.as_deref(),
                message.title,
                message.text,
                message.in_scope,
                message.out_of_scope,
                i64::from(message.is_task),
                i64::from(message.needs_ok),
                stored_time(message.posted_at)
            ],
        )
        .await?;
    Ok(id)
}

pub async fn messages_in(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<StoredMessage>> {
    fetch_all(
        connection,
        &format!("{MESSAGE_COLUMNS} WHERE messages.household_id = ?1 ORDER BY messages.posted_at, messages.rowid"),
        params![household_id],
        message_from_row,
    )
    .await
}

pub async fn message_with_id(
    connection: &Connection,
    household_id: &str,
    id: &str,
) -> HouseholdResult<Option<StoredMessage>> {
    fetch_optional(
        connection,
        &format!("{MESSAGE_COLUMNS} WHERE messages.household_id = ?1 AND messages.id = ?2"),
        params![household_id, id],
        message_from_row,
    )
    .await
}

pub async fn reply_count(connection: &Connection, post_id: &str) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM agentic_messages WHERE reply_to = ?1",
        params![post_id],
    )
    .await
}

pub async fn give_ok(
    connection: &Connection,
    post_id: &str,
    member_id: &str,
    at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agentic_messages SET ok_given_by_member_id = ?2, ok_given_at = ?3 WHERE id = ?1",
            params![post_id, member_id, stored_time(at)],
        )
        .await?;
    Ok(())
}

pub async fn pick_up(
    connection: &Connection,
    post_id: &str,
    picker: &Author,
    at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agentic_messages SET picked_up_by_member_id = ?2, picked_up_agent = ?3, picked_up_at = ?4 WHERE id = ?1",
            params![post_id, picker.member_id.as_str(), picker.agent.as_deref(), stored_time(at)],
        )
        .await?;
    Ok(())
}

pub async fn mark_done(
    connection: &Connection,
    post_id: &str,
    at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agentic_messages SET done_at = ?2 WHERE id = ?1",
            params![post_id, stored_time(at)],
        )
        .await?;
    Ok(())
}

pub async fn delete_thread(
    connection: &Connection,
    household_id: &str,
    post_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agentic_messages WHERE household_id = ?1 AND (id = ?2 OR reply_to = ?2)",
            params![household_id, post_id],
        )
        .await?;
    Ok(())
}

pub async fn delete_reply(
    connection: &Connection,
    household_id: &str,
    reply_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agentic_messages WHERE household_id = ?1 AND id = ?2 AND reply_to IS NOT NULL",
            params![household_id, reply_id],
        )
        .await?;
    Ok(())
}

pub async fn mark_agentic(
    connection: &Connection,
    household_id: &str,
    at: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO agentic_households (household_id, started_at) VALUES (?1, ?2)",
            params![household_id, at],
        )
        .await?;
    Ok(())
}

pub async fn is_agentic(connection: &Connection, household_id: &str) -> HouseholdResult<bool> {
    Ok(count_of(
        connection,
        "SELECT COUNT(*) FROM agentic_households WHERE household_id = ?1",
        params![household_id],
    )
    .await?
        > 0)
}

pub async fn ask(
    connection: &Connection,
    post_id: &str,
    member_id: &str,
    question: &str,
    at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agentic_messages SET waiting_on_member_id = ?2, waiting_question = ?3, asked_at = ?4 WHERE id = ?1",
            params![post_id, member_id, question, stored_time(at)],
        )
        .await?;
    Ok(())
}

pub async fn stop_waiting(connection: &Connection, post_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE agentic_messages SET waiting_on_member_id = NULL, waiting_question = NULL, asked_at = NULL WHERE id = ?1",
            params![post_id],
        )
        .await?;
    Ok(())
}
