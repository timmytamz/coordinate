use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{Answer, AskKey, NewAsk, StoredAsk};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::{
    count_of, fetch_all, fetch_optional, optional_time_column, stored_time, time_column,
};

const ALLOWED: &str = "allowed";
const SAID_NO: &str = "said_no";
const TAKEN_BACK: &str = "taken_back";
const ASK_COLUMNS: &str =
    "id, agent, to_do, words, cannot_be_undone, asked_at, answer, answered_at, used_at";
const MOST_ASKS_LISTED: i64 = 50;

fn stored_answer(answer: Answer) -> &'static str {
    match answer {
        Answer::Allowed => ALLOWED,
        Answer::SaidNo => SAID_NO,
        Answer::TakenBack => TAKEN_BACK,
    }
}

fn answer_from(text: Option<String>) -> HouseholdResult<Option<Answer>> {
    match text.as_deref() {
        None => Ok(None),
        Some(ALLOWED) => Ok(Some(Answer::Allowed)),
        Some(SAID_NO) => Ok(Some(Answer::SaidNo)),
        Some(TAKEN_BACK) => Ok(Some(Answer::TakenBack)),
        Some(other) => Err(HouseholdError::Corrupt(format!("unknown answer {other}"))),
    }
}

fn ask_from_row(row: &Row) -> HouseholdResult<StoredAsk> {
    Ok(StoredAsk {
        id: row.get(0)?,
        agent: row.get(1)?,
        to_do: row.get(2)?,
        words: row.get(3)?,
        cannot_be_undone: row.get::<i64>(4)? != 0,
        asked_at: time_column(row, 5)?,
        answer: answer_from(row.get(6)?)?,
        answered_at: optional_time_column(row, 7)?,
        used_at: optional_time_column(row, 8)?,
    })
}

pub async fn save_ask(connection: &Connection, ask: NewAsk<'_>) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO agent_asks (id, household_id, member_id, agent, kind, details_fingerprint, to_do, words, cannot_be_undone, asked_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                ask.id,
                ask.household_id,
                ask.member_id,
                ask.agent,
                ask.action.kind.as_str(),
                ask.details_fingerprint,
                ask.action.to_do.as_str(),
                ask.action.words.as_str(),
                i64::from(ask.action.cannot_be_undone),
                stored_time(ask.asked_at)
            ],
        )
        .await?;
    Ok(())
}

pub async fn newest_ask_like(
    connection: &Connection,
    key: &AskKey<'_>,
) -> HouseholdResult<Option<StoredAsk>> {
    fetch_optional(
        connection,
        &format!(
            "SELECT {ASK_COLUMNS} FROM agent_asks WHERE household_id = ?1 AND member_id = ?2 AND kind = ?3 AND details_fingerprint = ?4 ORDER BY asked_at DESC, rowid DESC LIMIT 1"
        ),
        params![
            key.household_id,
            key.member_id,
            key.kind,
            key.details_fingerprint
        ],
        ask_from_row,
    )
    .await
}

pub async fn asks_of(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<Vec<StoredAsk>> {
    fetch_all(
        connection,
        &format!(
            "SELECT {ASK_COLUMNS} FROM agent_asks WHERE household_id = ?1 AND member_id = ?2 AND asked_at > ?3 ORDER BY asked_at DESC, rowid DESC LIMIT {MOST_ASKS_LISTED}"
        ),
        params![household_id, member_id, stored_time(since)],
        ask_from_row,
    )
    .await
}

pub async fn ask_of(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    ask_id: &str,
) -> HouseholdResult<Option<StoredAsk>> {
    fetch_optional(
        connection,
        &format!(
            "SELECT {ASK_COLUMNS} FROM agent_asks WHERE household_id = ?1 AND member_id = ?2 AND id = ?3"
        ),
        params![household_id, member_id, ask_id],
        ask_from_row,
    )
    .await
}

pub async fn waiting_count(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    waiting_since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM agent_asks WHERE household_id = ?1 AND member_id = ?2 AND answer IS NULL AND asked_at > ?3",
        params![household_id, member_id, stored_time(waiting_since)],
    )
    .await
}

pub async fn answer_waiting_ask(
    connection: &Connection,
    ask_id: &str,
    answer: Answer,
    now: NaiveDateTime,
    waiting_since: NaiveDateTime,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE agent_asks SET answer = ?2, answered_at = ?3 WHERE id = ?1 AND answer IS NULL AND asked_at > ?4",
            params![
                ask_id,
                stored_answer(answer),
                stored_time(now),
                stored_time(waiting_since)
            ],
        )
        .await?;
    Ok(changed == 1)
}

pub async fn take_back_unused(
    connection: &Connection,
    ask_id: &str,
    now: NaiveDateTime,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE agent_asks SET answer = ?2, answered_at = ?3 WHERE id = ?1 AND answer = ?4 AND used_at IS NULL",
            params![ask_id, TAKEN_BACK, stored_time(now), ALLOWED],
        )
        .await?;
    Ok(changed == 1)
}

pub async fn use_allowed_ask(
    connection: &Connection,
    ask_id: &str,
    now: NaiveDateTime,
    allowed_since: NaiveDateTime,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE agent_asks SET used_at = ?2 WHERE id = ?1 AND answer = ?3 AND used_at IS NULL AND answered_at > ?4",
            params![ask_id, stored_time(now), ALLOWED, stored_time(allowed_since)],
        )
        .await?;
    Ok(changed == 1)
}

pub async fn forget_old_asks(
    connection: &Connection,
    household_id: &str,
    before: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agent_asks WHERE household_id = ?1 AND asked_at <= ?2",
            params![household_id, stored_time(before)],
        )
        .await?;
    Ok(())
}
