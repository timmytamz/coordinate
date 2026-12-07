use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::agent_seats::model::SeatReference;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const NOT_AGENTIC: &str = "Agents that Coordinate runs only work in an agentic household.";

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "list_agent_seats",
            "Agentic households: the agents Coordinate runs itself when someone writes @Claude or @Grok in Agentic Messaging. Shows whose key pays, the model, whether each is on or paused, and what it spent today against its daily limit in US dollars. Keys are added only in the app.",
            json!({}),
            &[],
        ),
        tool(
            "pause_agent_seat",
            "Pause an agent Coordinate runs, at once, for example when it is replying too much. Only a person can turn it back on, in the app.",
            json!({ "seat": { "type": "string", "enum": ["claude", "grok"] } }),
            &["seat"],
        ),
    ]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    if !matches!(tool_name, "list_agent_seats" | "pause_agent_seat") {
        return Ok(ToolOutcome::UnknownTool);
    }
    if !household.is_agentic().await? {
        return Err(HouseholdError::Forbidden(NOT_AGENTIC.into()));
    }
    let overview = match tool_name {
        "pause_agent_seat" => {
            let reference: SeatReference = parse(arguments)?;
            household.pause_agent_seat(actor, reference.seat).await?
        }
        _ => household.agent_seat_overview(actor).await?,
    };
    Ok(ToolOutcome::Answer(as_text(&overview)))
}
