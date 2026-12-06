use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::AiProvider;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, stored_time, time_column};

pub struct StoredLink {
    pub provider: AiProvider,
    pub model: String,
    pub sealed_key: String,
    pub address: Option<String>,
    pub linked_at: NaiveDateTime,
}

fn provider_text(provider: AiProvider) -> String {
    serde_json::to_value(provider)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn link_from_row(row: &Row) -> HouseholdResult<StoredLink> {
    Ok(StoredLink {
        provider: serde_json::from_value(serde_json::Value::String(row.get(0)?))?,
        model: row.get(1)?,
        sealed_key: row.get(2)?,
        address: row.get(3)?,
        linked_at: time_column(row, 4)?,
    })
}

pub async fn save_link(
    connection: &Connection,
    member_id: &str,
    link: &StoredLink,
) -> HouseholdResult<()> {
    connection.execute(
        "INSERT INTO ai_links (member_id, provider, model, sealed_key, address, linked_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
         ON CONFLICT (member_id) DO UPDATE SET provider = ?2, model = ?3, sealed_key = ?4, address = ?5, linked_at = ?6",
        params![member_id, provider_text(link.provider), link.model.as_str(), link.sealed_key.as_str(), link.address.clone(), stored_time(link.linked_at)],
    ).await?;
    Ok(())
}

pub async fn link_of(
    connection: &Connection,
    member_id: &str,
) -> HouseholdResult<Option<StoredLink>> {
    fetch_optional(
        connection,
        "SELECT provider, model, sealed_key, address, linked_at FROM ai_links WHERE member_id = ?1",
        params![member_id],
        link_from_row,
    )
    .await
}

pub async fn forget_link(connection: &Connection, member_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM ai_links WHERE member_id = ?1",
            params![member_id],
        )
        .await?;
    Ok(())
}

fn text_from_row(row: &Row) -> HouseholdResult<String> {
    Ok(row.get(0)?)
}

pub async fn save_sign_in(
    connection: &Connection,
    member_id: &str,
    verifier: &str,
    started_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO openrouter_sign_ins (member_id, verifier, started_at) VALUES (?1, ?2, ?3) \
         ON CONFLICT (member_id) DO UPDATE SET verifier = ?2, started_at = ?3",
            params![member_id, verifier, stored_time(started_at)],
        )
        .await?;
    Ok(())
}

pub async fn take_sign_in(
    connection: &Connection,
    member_id: &str,
    started_after: NaiveDateTime,
) -> HouseholdResult<Option<String>> {
    let verifier = fetch_optional(
        connection,
        "SELECT verifier FROM openrouter_sign_ins WHERE member_id = ?1 AND started_at > ?2",
        params![member_id, stored_time(started_after)],
        text_from_row,
    )
    .await?;
    connection
        .execute(
            "DELETE FROM openrouter_sign_ins WHERE member_id = ?1",
            params![member_id],
        )
        .await?;
    Ok(verifier)
}
