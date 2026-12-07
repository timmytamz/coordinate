use libsql::{Connection, params};

use crate::platform::errors::HouseholdResult;

pub const MEMBER_ITSELF: &str = "?1";
pub const MEMBERS_OF_HOUSEHOLD: &str = "SELECT id FROM members WHERE household_id = ?1";

const TALK_STATEMENTS: [&str; 7] = [
    "DELETE FROM talk_lines WHERE chat_id IN (SELECT id FROM talk_chats WHERE member_id IN ({members}))",
    "DELETE FROM talk_chats WHERE member_id IN ({members})",
    "DELETE FROM talk_waiting_changes WHERE member_id IN ({members})",
    "DELETE FROM openrouter_sign_ins WHERE member_id IN ({members})",
    "DELETE FROM ai_links WHERE member_id IN ({members})",
    "DELETE FROM agent_seats WHERE member_id IN ({members})",
    "DELETE FROM agent_plans WHERE member_id IN ({members})",
];

pub async fn forget_talk_of(
    connection: &Connection,
    members: &str,
    value: &str,
) -> HouseholdResult<()> {
    for statement in TALK_STATEMENTS {
        connection
            .execute(&statement.replace("{members}", members), params![value])
            .await?;
    }
    Ok(())
}
