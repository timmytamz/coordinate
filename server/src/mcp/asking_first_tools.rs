use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

pub fn catalogue() -> Vec<Value> {
    vec![tool(
        "list_asks_for_my_person",
        "Big actions wait until the person you work for taps Allow once in Coordinate: deleting the household, downloading or restoring a backup, making an owner, removing a person, spreadsheets, invite links and join codes, and paid replies. This lists your asks from the last 30 days and where each stands: waiting, allowed, done, said_no, taken_back or ran_out. Only a person in the app can answer; once allowed, call the same tool again with the same details within 30 minutes.",
        json!({}),
        &[],
    )]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    _arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    match tool_name {
        "list_asks_for_my_person" => {
            Ok(ToolOutcome::Answer(as_text(&household.asks(actor).await?)))
        }
        _ => Ok(ToolOutcome::UnknownTool),
    }
}
