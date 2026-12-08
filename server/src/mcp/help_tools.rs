use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::tool_calls::{ToolOutcome, as_text};
use super::tool_catalogue::tool;
use crate::platform::errors::HouseholdResult;

pub fn catalogue() -> Vec<Value> {
    vec![tool(
        "read_help",
        "Coordinate's help for people who aren't tech-savvy: setting up on a phone or computer, connecting an AI, inviting people, photographing food, and what each screen does. With no topic it lists every topic; with a topic id or a plain question (\"how do I invite my partner\") it gives the steps and phrases to say. Use it whenever the person asks how to do something in Coordinate, and answer from it in plain words.",
        json!({"topic": {"type": "string", "description": "A topic id from the list, or the person's question in their words."}}),
        &[],
    )]
}

pub async fn call(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    if tool_name != "read_help" {
        return super::version_tools::call(context, tool_name, arguments).await;
    }
    let answer = match arguments["topic"]
        .as_str()
        .filter(|topic| !topic.trim().is_empty())
    {
        Some(question) => as_text(&context.coordinate.help_about(question)),
        None => as_text(&context.coordinate.help_contents()),
    };
    Ok(ToolOutcome::Answer(answer))
}
