use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{BoardIdea, VoteCount};
use super::rules::status_from_stored;
use crate::feedback::store::kind_from_stored;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{count_of, fetch_all, fetch_optional, stored_time, time_column};

const SHARED_MONTH_FORMAT: &str = "%Y-%m";

fn board_idea_from_row(row: &Row) -> HouseholdResult<BoardIdea> {
    Ok(BoardIdea {
        id: row.get(0)?,
        kind: kind_from_stored(&row.get::<String>(1)?),
        message: row.get(2)?,
        status: status_from_stored(&row.get::<String>(3)?),
        shared_month: time_column(row, 4)?.format(SHARED_MONTH_FORMAT).to_string(),
        votes: row.get(5)?,
        has_my_vote: row.get::<i64>(6)? == 1,
    })
}

fn vote_count_from_row(row: &Row) -> HouseholdResult<VoteCount> {
    Ok(VoteCount {
        votes: row.get(0)?,
        has_my_vote: row.get::<i64>(1)? == 1,
    })
}

pub async fn ask_for_board(connection: &Connection, feedback_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO team_feedback_board (feedback_id) VALUES (?1)",
            params![feedback_id],
        )
        .await?;
    Ok(())
}

pub async fn set_on_board(
    connection: &Connection,
    feedback_id: &str,
    is_on_board: bool,
) -> HouseholdResult<u64> {
    Ok(connection
        .execute(
            "UPDATE team_feedback_board SET on_board = ?2 WHERE feedback_id = ?1",
            params![feedback_id, i64::from(is_on_board)],
        )
        .await?)
}

pub async fn take_off_board(
    connection: &Connection,
    feedback_id: &str,
    removal_key_hash: &str,
) -> HouseholdResult<u64> {
    let removed = connection
        .execute(
            "DELETE FROM team_feedback_board WHERE feedback_id = ?1 AND EXISTS (SELECT 1 FROM team_feedback WHERE id = ?1 AND removal_key_hash = ?2)",
            params![feedback_id, removal_key_hash],
        )
        .await?;
    if removed > 0 {
        connection
            .execute(
                "DELETE FROM team_feedback_votes WHERE feedback_id = ?1",
                params![feedback_id],
            )
            .await?;
    }
    Ok(removed)
}

pub async fn ideas_on_board(
    connection: &Connection,
    voter: &str,
) -> HouseholdResult<Vec<BoardIdea>> {
    fetch_all(
        connection,
        "SELECT team_feedback.id, kind, message, status, received_at, (SELECT COUNT(*) FROM team_feedback_votes AS votes WHERE votes.feedback_id = team_feedback.id), EXISTS (SELECT 1 FROM team_feedback_votes AS mine WHERE mine.feedback_id = team_feedback.id AND mine.voter = ?1) FROM team_feedback JOIN team_feedback_board AS board ON board.feedback_id = team_feedback.id WHERE board.on_board = 1 ORDER BY received_at DESC, team_feedback.rowid DESC",
        params![voter],
        board_idea_from_row,
    )
    .await
}

pub async fn vote_count(
    connection: &Connection,
    feedback_id: &str,
    voter: &str,
) -> HouseholdResult<VoteCount> {
    let count = fetch_optional(
        connection,
        "SELECT COUNT(*), COALESCE(MAX(voter = ?2), 0) FROM team_feedback_votes WHERE feedback_id = ?1",
        params![feedback_id, voter],
        vote_count_from_row,
    )
    .await?;
    Ok(count.unwrap_or(VoteCount {
        votes: 0,
        has_my_vote: false,
    }))
}

pub async fn add_vote(
    connection: &Connection,
    feedback_id: &str,
    voter: &str,
    network: &str,
    voted_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO team_feedback_votes (feedback_id, voter, network, voted_at) VALUES (?1, ?2, ?3, ?4)",
            params![feedback_id, voter, network, stored_time(voted_at)],
        )
        .await?;
    Ok(())
}

pub async fn remove_vote(
    connection: &Connection,
    feedback_id: &str,
    voter: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM team_feedback_votes WHERE feedback_id = ?1 AND voter = ?2",
            params![feedback_id, voter],
        )
        .await?;
    Ok(())
}

pub async fn forget_voter(connection: &Connection, voter: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM team_feedback_votes WHERE voter = ?1",
            params![voter],
        )
        .await?;
    Ok(())
}

pub async fn votes_from_network_since(
    connection: &Connection,
    network: &str,
    since: NaiveDateTime,
) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM team_feedback_votes WHERE network = ?1 AND voted_at > ?2",
        params![network, stored_time(since)],
    )
    .await
}
