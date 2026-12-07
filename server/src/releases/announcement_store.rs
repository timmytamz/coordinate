use chrono::{DateTime, Utc};
use libsql::{Connection, Row, params};

use crate::notifications::model::{InboxItem, InboxKind};
use crate::notifications::wording::UPDATING_TITLE;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_all, fetch_optional, stored_time, time_column};

pub const REACHED_BY_BANNER: &str = "banner";
pub const REACHED_IN_APP: &str = "in_app";

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

fn update_item(row: &Row) -> HouseholdResult<InboxItem> {
    let announcement: String = row.get(0)?;
    Ok(InboxItem {
        kind: InboxKind::Update,
        id: announcement.clone(),
        title: UPDATING_TITLE.to_string(),
        detail: Some(announcement),
        from_member_id: None,
        from_name: None,
        starts_at: None,
        at: time_column(row, 1)?.and_utc(),
        is_new: false,
    })
}

fn utc(moment: DateTime<Utc>) -> String {
    stored_time(moment.naive_utc())
}

pub async fn noted_version(
    connection: &Connection,
    product: &str,
) -> HouseholdResult<Option<String>> {
    fetch_optional(
        connection,
        "SELECT version FROM product_versions WHERE product = ?1",
        params![product],
        text_from_row,
    )
    .await
}

pub async fn note_first_version(
    connection: &Connection,
    product: &str,
    version: &str,
    now: DateTime<Utc>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO product_versions (product, version, noted_at) VALUES (?1, ?2, ?3)",
            params![product, version, utc(now)],
        )
        .await?;
    Ok(())
}

pub async fn claim_newer_version(
    connection: &Connection,
    product: &str,
    noted: &str,
    newer: &str,
    now: DateTime<Utc>,
) -> HouseholdResult<bool> {
    let claimed = connection
        .execute(
            "UPDATE product_versions SET version = ?1, noted_at = ?2 WHERE product = ?3 AND version = ?4",
            params![newer, utc(now), product, noted],
        )
        .await?;
    Ok(claimed == 1)
}

pub async fn people_to_tell(connection: &Connection) -> HouseholdResult<Vec<String>> {
    fetch_all(
        connection,
        "SELECT id FROM members WHERE account_id IS NOT NULL AND left_at IS NULL",
        (),
        text_from_row,
    )
    .await
}

pub async fn had_update_banner_since(
    connection: &Connection,
    member_id: &str,
    since: DateTime<Utc>,
) -> HouseholdResult<bool> {
    let found = fetch_optional(
        connection,
        "SELECT announcement FROM update_notices WHERE member_id = ?1 AND reached = ?2 AND sent_at > ?3 LIMIT 1",
        params![member_id, REACHED_BY_BANNER, utc(since)],
        text_from_row,
    )
    .await?;
    Ok(found.is_some())
}

pub async fn record_update_notice(
    connection: &Connection,
    announcement: &str,
    member_id: &str,
    now: DateTime<Utc>,
    reached: &str,
) -> HouseholdResult<bool> {
    let recorded = connection
        .execute(
            "INSERT OR IGNORE INTO update_notices (announcement, member_id, sent_at, reached) VALUES (?1, ?2, ?3, ?4)",
            params![announcement, member_id, utc(now), reached],
        )
        .await?;
    Ok(recorded == 1)
}

pub async fn updates_in_inbox(
    connection: &Connection,
    member_id: &str,
    since: DateTime<Utc>,
) -> HouseholdResult<Vec<InboxItem>> {
    fetch_all(
        connection,
        "SELECT announcement, sent_at FROM update_notices WHERE member_id = ?1 AND sent_at > ?2",
        params![member_id, utc(since)],
        update_item,
    )
    .await
}

pub async fn forget_old_update_notices(
    connection: &Connection,
    before: DateTime<Utc>,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM update_notices WHERE sent_at < ?1",
            params![utc(before)],
        )
        .await?;
    Ok(())
}
