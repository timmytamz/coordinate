use libsql::{Connection, Row, params};

use super::model::TeamSharing;
use super::team_delivery::TeamReceipt;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional};

pub struct SharingRecord {
    pub state: TeamSharing,
    pub reply_email: Option<String>,
    pub receipt: Option<TeamReceipt>,
    pub team_address: Option<String>,
}

pub struct TeamCopy {
    pub receipt: TeamReceipt,
    pub team_address: String,
}

const SHARING_COLUMNS: &str = "sharing.state, sharing.reply_email, sharing.team_feedback_id, sharing.removal_key, sharing.team_address";

pub fn stored_sharing(state: Option<&str>) -> TeamSharing {
    match state {
        Some("sent_to_team") => TeamSharing::SentToTeam,
        Some("could_not_reach_team") => TeamSharing::CouldNotReachTeam,
        _ => TeamSharing::OnlyHere,
    }
}

fn record_from_row(row: &Row) -> HouseholdResult<SharingRecord> {
    let team_feedback_id: Option<String> = row.get(2)?;
    let removal_key: Option<String> = row.get(3)?;
    Ok(SharingRecord {
        state: stored_sharing(row.get::<Option<String>>(0)?.as_deref()),
        reply_email: row.get(1)?,
        receipt: team_feedback_id
            .zip(removal_key)
            .map(|(id, removal_key)| TeamReceipt { id, removal_key }),
        team_address: row.get(4)?,
    })
}

fn team_copy_from_row(row: &Row) -> HouseholdResult<TeamCopy> {
    Ok(TeamCopy {
        receipt: TeamReceipt {
            id: row.get(0)?,
            removal_key: row.get(1)?,
        },
        team_address: row.get(2)?,
    })
}

async fn team_copies_where(
    connection: &Connection,
    members_condition: &str,
    owner_id: &str,
) -> HouseholdResult<Vec<TeamCopy>> {
    let statement = format!(
        "SELECT sharing.team_feedback_id, sharing.removal_key, sharing.team_address
         FROM feedback_sharing AS sharing JOIN feedback ON feedback.id = sharing.feedback_id
         WHERE sharing.state = 'sent_to_team' AND sharing.team_address IS NOT NULL
         AND feedback.member_id IN (SELECT id FROM members WHERE {members_condition} = ?1)"
    );
    fetch_all(
        connection,
        &statement,
        params![owner_id],
        team_copy_from_row,
    )
    .await
}

pub async fn team_copies_of_account(
    connection: &Connection,
    account_id: &str,
) -> HouseholdResult<Vec<TeamCopy>> {
    team_copies_where(connection, "account_id", account_id).await
}

pub async fn team_copies_of_household(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<Vec<TeamCopy>> {
    team_copies_where(connection, "household_id", household_id).await
}

pub async fn sharing_of(
    connection: &Connection,
    member_id: &str,
    feedback_id: &str,
) -> HouseholdResult<Option<SharingRecord>> {
    fetch_optional(
        connection,
        &format!(
            "SELECT {SHARING_COLUMNS} FROM feedback LEFT JOIN feedback_sharing AS sharing ON sharing.feedback_id = feedback.id
             WHERE feedback.id = ?1 AND feedback.member_id = ?2"
        ),
        params![feedback_id, member_id],
        record_from_row,
    )
    .await
}

pub async fn mark_unreached(
    connection: &Connection,
    feedback_id: &str,
    reply_email: Option<&str>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO feedback_sharing (feedback_id, state, reply_email) VALUES (?1, 'could_not_reach_team', ?2)
             ON CONFLICT (feedback_id) DO UPDATE SET state = excluded.state, reply_email = excluded.reply_email",
            params![feedback_id, reply_email],
        )
        .await?;
    Ok(())
}

pub async fn mark_sent(
    connection: &Connection,
    feedback_id: &str,
    copy: &TeamCopy,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO feedback_sharing (feedback_id, state, reply_email, team_feedback_id, removal_key, team_address) VALUES (?1, 'sent_to_team', NULL, ?2, ?3, ?4)
             ON CONFLICT (feedback_id) DO UPDATE SET state = excluded.state, reply_email = NULL, team_feedback_id = excluded.team_feedback_id, removal_key = excluded.removal_key, team_address = excluded.team_address",
            params![feedback_id, copy.receipt.id.as_str(), copy.receipt.removal_key.as_str(), copy.team_address.as_str()],
        )
        .await?;
    Ok(())
}
