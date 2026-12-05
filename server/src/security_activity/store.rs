use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::SecurityActivity;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, stored_time, time_column};

fn activity_from_row(row: &Row) -> HouseholdResult<SecurityActivity> {
    Ok(SecurityActivity {
        what: row.get(0)?,
        device: row.get(1)?,
        at: time_column(row, 2)?,
    })
}

pub async fn insert_activity(
    connection: &Connection,
    account_id: &str,
    what: &str,
    device: &str,
    now: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO security_activity (account_id, what, device, happened_at) VALUES (?1, ?2, ?3, ?4)",
            params![account_id, what, device, stored_time(now)],
        )
        .await?;
    Ok(())
}

pub async fn forget_activity_before(
    connection: &Connection,
    cut_off: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM security_activity WHERE happened_at < ?1",
            params![stored_time(cut_off)],
        )
        .await?;
    Ok(())
}

pub async fn activity_since(
    connection: &Connection,
    account_id: &str,
    cut_off: NaiveDateTime,
) -> HouseholdResult<Vec<SecurityActivity>> {
    fetch_all(
        connection,
        "SELECT what, device, happened_at FROM security_activity WHERE account_id = ?1 AND happened_at >= ?2 ORDER BY happened_at DESC, rowid DESC",
        params![account_id, stored_time(cut_off)],
        activity_from_row,
    )
    .await
}

pub async fn forget_activity_of(connection: &Connection, account_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM security_activity WHERE account_id = ?1",
            params![account_id],
        )
        .await?;
    Ok(())
}
