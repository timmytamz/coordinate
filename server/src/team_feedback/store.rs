use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::contact_details::may_contain_contact_details;
use super::model::{BoardPlace, SharedFeedback};
use super::rules::{status_from_stored, stored_status};
use crate::feedback::model::FeedbackKind;
use crate::feedback::store::{kind_from_stored, stored_kind};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{count_of, fetch_all, fetch_optional, stored_time, time_column};

use super::model::TriageStatus;

const SHARED_FEEDBACK_COLUMNS: &str = "team_feedback.id, kind, message, app_version, received_at, status, tags, reply_email, board.feedback_id IS NOT NULL, COALESCE(board.on_board, 0), (SELECT COUNT(*) FROM team_feedback_votes AS votes WHERE votes.feedback_id = team_feedback.id)";
const SHARED_FEEDBACK_TABLES: &str =
    "team_feedback LEFT JOIN team_feedback_board AS board ON board.feedback_id = team_feedback.id";

pub struct ArrivingFeedback<'feedback> {
    pub id: &'feedback str,
    pub kind: FeedbackKind,
    pub message: &'feedback str,
    pub reply_email: Option<&'feedback str>,
    pub app_version: &'feedback str,
    pub received_at: NaiveDateTime,
    pub removal_key_hash: &'feedback str,
}

fn shared_feedback_from_row(row: &Row) -> HouseholdResult<SharedFeedback> {
    let tags: String = row.get(6)?;
    let message: String = row.get(2)?;
    Ok(SharedFeedback {
        id: row.get(0)?,
        kind: kind_from_stored(&row.get::<String>(1)?),
        may_contain_contact_details: may_contain_contact_details(&message),
        message,
        app_version: row.get(3)?,
        received_at: time_column(row, 4)?,
        status: status_from_stored(&row.get::<String>(5)?),
        tags: serde_json::from_str(&tags)?,
        reply_email: row.get(7)?,
        board: BoardPlace {
            wants_board: row.get::<i64>(8)? == 1,
            on_board: row.get::<i64>(9)? == 1,
            votes: row.get(10)?,
        },
    })
}

pub async fn arrivals_since(
    connection: &Connection,
    sender: &str,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM team_feedback_arrivals WHERE sender = ?1 AND arrived_at > ?2",
        params![sender, stored_time(since)],
    )
    .await
}

pub async fn arrivals_from_everyone_since(
    connection: &Connection,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM team_feedback_arrivals WHERE arrived_at > ?1",
        params![stored_time(since)],
    )
    .await
}

pub async fn note_arrival(
    connection: &Connection,
    sender: &str,
    arrived_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO team_feedback_arrivals (sender, arrived_at) VALUES (?1, ?2)",
            params![sender, stored_time(arrived_at)],
        )
        .await?;
    Ok(())
}

pub async fn forget_before(
    connection: &Connection,
    arrivals_before: NaiveDateTime,
    feedback_before: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM team_feedback_arrivals WHERE arrived_at < ?1",
            params![stored_time(arrivals_before)],
        )
        .await?;
    connection
        .execute(
            "DELETE FROM team_feedback WHERE received_at < ?1",
            params![stored_time(feedback_before)],
        )
        .await?;
    Ok(())
}

pub async fn insert_shared_feedback(
    connection: &Connection,
    feedback: ArrivingFeedback<'_>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO team_feedback (id, kind, message, reply_email, app_version, received_at, removal_key_hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                feedback.id,
                stored_kind(feedback.kind),
                feedback.message,
                feedback.reply_email,
                feedback.app_version,
                stored_time(feedback.received_at),
                feedback.removal_key_hash
            ],
        )
        .await?;
    Ok(())
}

pub async fn delete_with_removal_key(
    connection: &Connection,
    id: &str,
    removal_key_hash: &str,
) -> HouseholdResult<u64> {
    Ok(connection
        .execute(
            "DELETE FROM team_feedback WHERE id = ?1 AND removal_key_hash = ?2",
            params![id, removal_key_hash],
        )
        .await?)
}

pub async fn every_shared_feedback(
    connection: &Connection,
) -> HouseholdResult<Vec<SharedFeedback>> {
    let statement = format!(
        "SELECT {SHARED_FEEDBACK_COLUMNS} FROM {SHARED_FEEDBACK_TABLES} ORDER BY received_at DESC, team_feedback.rowid DESC"
    );
    fetch_all(connection, &statement, (), shared_feedback_from_row).await
}

pub async fn one_shared_feedback(
    connection: &Connection,
    id: &str,
) -> HouseholdResult<Option<SharedFeedback>> {
    let statement = format!(
        "SELECT {SHARED_FEEDBACK_COLUMNS} FROM {SHARED_FEEDBACK_TABLES} WHERE team_feedback.id = ?1"
    );
    fetch_optional(
        connection,
        &statement,
        params![id],
        shared_feedback_from_row,
    )
    .await
}

pub async fn save_triage(
    connection: &Connection,
    id: &str,
    status: TriageStatus,
    tags: &[String],
) -> HouseholdResult<()> {
    connection
        .execute(
            "UPDATE team_feedback SET status = ?2, tags = ?3 WHERE id = ?1",
            params![id, stored_status(status), serde_json::to_string(tags)?],
        )
        .await?;
    Ok(())
}
