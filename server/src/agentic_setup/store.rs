use libsql::{Connection, params};

use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{count_of, fetch_all};

pub const HIDDEN: &str = "hidden";

pub async fn choices_of(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
) -> HouseholdResult<Vec<String>> {
    fetch_all(
        connection,
        "SELECT choice FROM agentic_setup_choices WHERE household_id = ?1 AND member_id = ?2",
        params![household_id, member_id],
        |row| Ok(row.get::<String>(0)?),
    )
    .await
}

pub async fn save_choice(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    choice: &str,
    at: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO agentic_setup_choices (household_id, member_id, choice, chosen_at) VALUES (?1, ?2, ?3, ?4)",
            params![household_id, member_id, choice, at],
        )
        .await?;
    Ok(())
}

pub async fn forget_choice(
    connection: &Connection,
    household_id: &str,
    member_id: &str,
    choice: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM agentic_setup_choices WHERE household_id = ?1 AND member_id = ?2 AND choice = ?3",
            params![household_id, member_id, choice],
        )
        .await?;
    Ok(())
}

pub async fn has_agent_message(
    connection: &Connection,
    household_id: &str,
) -> HouseholdResult<bool> {
    Ok(count_of(
        connection,
        "SELECT COUNT(*) FROM agentic_messages WHERE household_id = ?1 AND agent IS NOT NULL",
        params![household_id],
    )
    .await?
        > 0)
}
