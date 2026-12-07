use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::tool_calls::{ToolOutcome, as_text};
use super::tool_catalogue::tool;
use crate::platform::errors::HouseholdResult;

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_version",
            "Which version of Coordinate this home runs (and of anything added to it), like \"Coordinate v1.7.0\". It updates by itself.",
            json!({}),
            &[],
        ),
        tool(
            "read_whats_new",
            "What changed in each recent version, newest first, for Coordinate and anything added to it. Use it when the person asks what's new or what an update brought.",
            json!({}),
            &[],
        ),
    ]
}

pub async fn call(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "read_version" => as_text(&context.coordinate.version_summary()),
        "read_whats_new" => as_text(&context.coordinate.whats_new()),
        _ => return super::trip_tool_calls::call_for_member(context, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}
