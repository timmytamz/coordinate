use libsql::{Connection, Row, params};

use crate::platform::errors::HouseholdResult;
use crate::platform::rows::fetch_optional;

pub struct InviteRow {
    pub trip_id: String,
    pub invited_by: String,
}

fn invite_from_row(row: &Row) -> HouseholdResult<InviteRow> {
    Ok(InviteRow {
        trip_id: row.get(0)?,
        invited_by: row.get(1)?,
    })
}

pub struct NewInviteRow<'row> {
    pub token_hash: &'row str,
    pub trip_id: &'row str,
    pub household_id: &'row str,
    pub invited_by: &'row str,
}

pub async fn replace_invite(
    connection: &Connection,
    invite: NewInviteRow<'_>,
) -> HouseholdResult<()> {
    forget_invite(connection, invite.trip_id).await?;
    connection
        .execute(
            "INSERT INTO trip_invites (token_hash, trip_id, household_id, invited_by) VALUES (?1, ?2, ?3, ?4)",
            params![invite.token_hash, invite.trip_id, invite.household_id, invite.invited_by],
        )
        .await?;
    Ok(())
}

pub async fn invite_with_token(
    connection: &Connection,
    token_hash: &str,
) -> HouseholdResult<Option<InviteRow>> {
    fetch_optional(
        connection,
        "SELECT trip_id, invited_by FROM trip_invites WHERE token_hash = ?1",
        params![token_hash],
        invite_from_row,
    )
    .await
}

pub async fn forget_invite(connection: &Connection, trip_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM trip_invites WHERE trip_id = ?1",
            params![trip_id],
        )
        .await?;
    Ok(())
}
