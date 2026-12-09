use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::agentic_setup::model::StepToSkip;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_setup_progress",
            "Agentic households: the 4 setup steps for the person you work for (connect your AI, add a second AI, choose how agents reply by themselves, send a test message), which are done or skipped, who did them, what comes next and how an agent can help with each.",
            json!({}),
            &[],
        ),
        tool(
            "skip_setup_step",
            "Skip one setup step for the person you work for, or whole_setup to hide the setup card for them. Only skips: keys, plan links and limits are set up by a person in the app.",
            json!({ "step": { "type": "string", "enum": ["connect_your_ai", "add_a_second_ai", "how_agents_reply", "send_a_test_message", "whole_setup"] } }),
            &["step"],
        ),
    ]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let progress = match tool_name {
        "read_setup_progress" => household.agentic_setup(actor).await?,
        "skip_setup_step" => {
            household
                .skip_setup_step(actor, parse::<StepToSkip>(arguments)?)
                .await?
        }
        _ => return super::asking_first_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(as_text(&progress)))
}
