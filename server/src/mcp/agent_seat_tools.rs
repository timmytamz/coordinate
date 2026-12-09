use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::agent_seats::model::SeatReference;
use crate::agent_seats::plan_model::ThreadRunsOnChoice;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const NOT_AGENTIC: &str = "Agents that Coordinate runs only work in an agentic household.";

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "list_agent_seats",
            "Agentic households: the agents Coordinate runs itself when someone writes @Claude or @Grok in Agentic Messaging. Shows whose key pays, the model, whether each is on or paused, and what it spent today against its daily limit in US dollars. Also lists subscriptions: Claude scheduled tasks and Grok email automations Coordinate wakes instead of paying. Keys and tokens are added only in the app and never shown.",
            json!({}),
            &[],
        ),
        tool(
            "choose_how_agents_run",
            "Choose how agents Coordinate runs answer in one thread: subscription wakes them on their owner's Claude or SuperGrok plan (no API cost, a few minutes), api_key answers in seconds and costs from the daily limit, and waits until your person taps Allow once in Coordinate.",
            json!({
                "post_id": { "type": "string" },
                "agents_run_on": { "type": "string", "enum": ["subscription", "api_key"] }
            }),
            &["post_id", "agents_run_on"],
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
    if !matches!(
        tool_name,
        "list_agent_seats" | "pause_agent_seat" | "choose_how_agents_run"
    ) {
        return super::agentic_setup_tools::call(household, actor, tool_name, arguments).await;
    }
    if !household.is_agentic().await? {
        return Err(HouseholdError::Forbidden(NOT_AGENTIC.into()));
    }
    if tool_name == "choose_how_agents_run" {
        let choice: ThreadRunsOnChoice = parse(arguments)?;
        let running = household
            .choose_how_agents_run(actor, &choice.post_id, choice.agents_run_on)
            .await?;
        return Ok(ToolOutcome::Answer(as_text(&running)));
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
