use libsql::{Connection, params};

use crate::platform::errors::HouseholdResult;

pub async fn choose_board(connection: &Connection, feedback_id: &str) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT OR IGNORE INTO feedback_board_choice (feedback_id) VALUES (?1)",
            params![feedback_id],
        )
        .await?;
    Ok(())
}

pub async fn forget_board_choice(
    connection: &Connection,
    feedback_id: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM feedback_board_choice WHERE feedback_id = ?1",
            params![feedback_id],
        )
        .await?;
    Ok(())
}
