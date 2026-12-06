use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::ToolCall;
use crate::platform::errors::HouseholdResult;
use crate::platform::ids::new_id;
use crate::platform::rows::{fetch_optional, stored_time};

pub struct StoredWaitingChange {
    pub call: ToolCall,
    pub ai_name: String,
}

fn waiting_from_row(row: &Row) -> HouseholdResult<StoredWaitingChange> {
    Ok(StoredWaitingChange {
        call: ToolCall {
            id: row.get(0)?,
            name: row.get(1)?,
            arguments: serde_json::from_str(&row.get::<String>(2)?)?,
        },
        ai_name: row.get(3)?,
    })
}

pub async fn save_waiting_change(
    connection: &Connection,
    member_id: &str,
    call: &ToolCall,
    ai_name: &str,
    now: NaiveDateTime,
) -> HouseholdResult<String> {
    let id = new_id();
    connection.execute(
        "INSERT INTO talk_waiting_changes (id, member_id, tool_name, arguments, ai_name, made_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id.as_str(), member_id, call.name.as_str(), call.arguments.to_string(), ai_name, stored_time(now)],
    ).await?;
    Ok(id)
}

pub async fn waiting_change(
    connection: &Connection,
    member_id: &str,
    waiting_id: &str,
    oldest_kept: NaiveDateTime,
) -> HouseholdResult<Option<StoredWaitingChange>> {
    fetch_optional(
        connection,
        "SELECT id, tool_name, arguments, ai_name FROM talk_waiting_changes WHERE id = ?1 AND member_id = ?2 AND made_at >= ?3",
        params![waiting_id, member_id, stored_time(oldest_kept)],
        waiting_from_row,
    )
    .await
}

pub async fn drop_waiting_change(
    connection: &Connection,
    member_id: &str,
    waiting_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM talk_waiting_changes WHERE id = ?1 AND member_id = ?2",
            params![waiting_id, member_id],
        )
        .await?;
    Ok(())
}
