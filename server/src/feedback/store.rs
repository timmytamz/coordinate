use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{FeedbackKind, SentFeedback};
use super::sharing_store::stored_sharing;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{count_of, fetch_all, fetch_optional, stored_time, time_column};

pub struct StoredFeedback<'feedback> {
    pub member_id: &'feedback str,
    pub kind: FeedbackKind,
    pub message: &'feedback str,
    pub sent_at: NaiveDateTime,
}

pub fn stored_kind(kind: FeedbackKind) -> &'static str {
    match kind {
        FeedbackKind::Idea => "idea",
        FeedbackKind::Broken => "broken",
        FeedbackKind::Praise => "praise",
    }
}

pub fn kind_from_stored(stored: &str) -> FeedbackKind {
    match stored {
        "broken" => FeedbackKind::Broken,
        "praise" => FeedbackKind::Praise,
        _ => FeedbackKind::Idea,
    }
}

fn feedback_from_row(row: &Row) -> HouseholdResult<SentFeedback> {
    Ok(SentFeedback {
        id: row.get(0)?,
        kind: kind_from_stored(&row.get::<String>(1)?),
        message: row.get(2)?,
        sent_at: time_column(row, 3)?,
        team_sharing: stored_sharing(row.get::<Option<String>>(4)?.as_deref()),
    })
}

pub async fn sent_since(
    connection: &Connection,
    member_id: &str,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM feedback WHERE member_id = ?1 AND sent_at > ?2",
        params![member_id, stored_time(since)],
    )
    .await
}

pub async fn insert_feedback(
    connection: &Connection,
    feedback: StoredFeedback<'_>,
) -> HouseholdResult<String> {
    let id = new_id();
    connection.execute(
        "INSERT INTO feedback (id, member_id, kind, message, sent_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id.as_str(), feedback.member_id, stored_kind(feedback.kind), feedback.message, stored_time(feedback.sent_at)],
    ).await?;
    Ok(id)
}

pub async fn one_feedback(
    connection: &Connection,
    member_id: &str,
    feedback_id: &str,
) -> HouseholdResult<Option<SentFeedback>> {
    fetch_optional(
        connection,
        "SELECT feedback.id, feedback.kind, feedback.message, feedback.sent_at, sharing.state FROM feedback LEFT JOIN feedback_sharing AS sharing ON sharing.feedback_id = feedback.id WHERE feedback.member_id = ?1 AND feedback.id = ?2",
        params![member_id, feedback_id],
        feedback_from_row,
    )
    .await
}

pub async fn feedback_from(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Vec<SentFeedback>> {
    fetch_all(
        connection,
        "SELECT feedback.id, feedback.kind, feedback.message, feedback.sent_at, sharing.state FROM feedback LEFT JOIN feedback_sharing AS sharing ON sharing.feedback_id = feedback.id WHERE feedback.member_id = ?1 ORDER BY feedback.rowid DESC",
        params![member_id],
        feedback_from_row,
    )
    .await
}

pub async fn delete_feedback(
    connection: &Connection,
    member_id: &str,
    feedback_id: &str,
) -> HouseholdResult<u64> {
    Ok(connection
        .execute(
            "DELETE FROM feedback WHERE id = ?1 AND member_id = ?2",
            params![feedback_id, member_id],
        )
        .await?)
}
