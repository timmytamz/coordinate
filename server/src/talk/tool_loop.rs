use std::time::Instant;

use serde_json::Value;

use super::conversation::ask_ai;
use super::model::{
    AiConnection, ToolCall, ToolResult, TurnOutcome, TurnTally, WaitingCall, WhoCanTap,
};
use super::providers::wire_for;
use super::taps::{is_offered_in_talk, question_before, things_added_by};
use super::transport::AiTransport;
use super::wire::{person_message, read_reply, request_body, tool_results_messages};
use crate::mcp::agent_context::AgentContext;
use crate::mcp::session::{logged_outcome, offered_tools};
use crate::mcp::tool_calls::ToolOutcome;
use crate::platform::errors::{AI_DID_NOT_ANSWER, HouseholdError, HouseholdResult};

pub const MOST_ROUNDS: usize = 8;
pub const STOPPED_AFTER_MOST_ROUNDS: &str = "I stopped after 8 steps so I don't run up your AI bill. Anything already done is listed with Undo.";
const WAITING_FOR_A_TAP: &str = "Not done yet: this waits for the person to tap yes in Coordinate. Ask them plainly, in one short sentence.";
const ALREADY_WAITING: &str = "Not done: another change is already waiting for the person's tap. Ask about one thing at a time.";
const NOT_OFFERED_HERE: &str = "That tool isn't available when talking inside Coordinate.";
const NOTHING_SAID: &str = "Done.";
const NEEDS_A_PERSON: &str = "Not done: this needs a person's tap and nobody is here to tap. Use ask_person, or post a task with needs_ok, and stop.";
pub const STOPPED_FOR_TIME: &str =
    "I ran out of time, so I stopped here. Anything already done is in the household's history.";
const STOPPED_PARTWAY: &str =
    "Your AI stopped answering partway. What it already did is listed with Undo.";

pub struct TurnPlan<'turn> {
    pub transport: &'turn dyn AiTransport,
    pub connection: &'turn AiConnection,
    pub context: &'turn AgentContext,
    pub system: String,
    pub opening: String,
    pub who_can_tap: WhoCanTap,
    pub stop_by: Option<Instant>,
}

pub async fn talk_tools(context: &AgentContext) -> HouseholdResult<Vec<Value>> {
    Ok(offered_tools(context)
        .await?
        .into_iter()
        .filter(|tool| is_offered_in_talk(tool["name"].as_str().unwrap_or_default()))
        .collect())
}

pub async fn run_turn(plan: TurnPlan<'_>) -> HouseholdResult<TurnOutcome> {
    let wire = wire_for(plan.connection.provider);
    let tools = talk_tools(plan.context).await?;
    let mut messages = vec![person_message(&plan.opening)];
    let mut tally = TurnTally::default();
    for round in 0..MOST_ROUNDS {
        if round > 0
            && plan
                .stop_by
                .is_some_and(|stop_by| Instant::now() >= stop_by)
        {
            return Ok(tally.outcome(STOPPED_FOR_TIME));
        }
        let body = request_body(
            wire,
            &plan.connection.model,
            &plan.system,
            &tools,
            &messages,
        );
        let turn = match ask_ai(plan.transport, plan.connection, &body).await {
            Ok(answer) => read_reply(wire, &answer).ok_or_else(unreadable_reply),
            Err(problem) => Err(problem),
        };
        let turn = match turn {
            Ok(turn) => {
                tally.usage.read += turn.usage.read;
                tally.usage.written += turn.usage.written;
                turn
            }
            Err(_) if tally.has_acted => return Ok(tally.outcome(STOPPED_PARTWAY)),
            Err(problem) => return Err(problem),
        };
        messages.push(turn.said_as_sent.clone());
        if turn.tool_calls.is_empty() {
            let text = if turn.text.trim().is_empty() {
                NOTHING_SAID
            } else {
                turn.text.as_str()
            };
            return Ok(tally.outcome(text));
        }
        let mut results = Vec::new();
        for call in turn.tool_calls {
            results.push(result_for(&plan, call, &mut tally).await);
        }
        messages.extend(tool_results_messages(wire, &results));
    }
    Ok(tally.outcome(STOPPED_AFTER_MOST_ROUNDS))
}

fn unreadable_reply() -> HouseholdError {
    HouseholdError::AiTrouble {
        code: AI_DID_NOT_ANSWER,
        message: "Your AI sent something Coordinate couldn't read. Nothing more was changed."
            .into(),
    }
}

fn answered(call: &ToolCall, text: &str, is_problem: bool) -> ToolResult {
    ToolResult {
        call_id: call.id.clone(),
        name: call.name.clone(),
        text: text.to_string(),
        is_problem,
    }
}

async fn result_for(plan: &TurnPlan<'_>, call: ToolCall, tally: &mut TurnTally) -> ToolResult {
    let context = plan.context;
    if !is_offered_in_talk(&call.name) {
        return answered(&call, NOT_OFFERED_HERE, true);
    }
    if let Some(question) = question_before(&call, tally.things_added) {
        if plan.who_can_tap == WhoCanTap::NobodyHere {
            return answered(&call, NEEDS_A_PERSON, true);
        }
        if tally.waiting_call.is_some() {
            return answered(&call, ALREADY_WAITING, true);
        }
        let result = answered(&call, WAITING_FOR_A_TAP, false);
        tally.has_acted = true;
        tally.waiting_call = Some(WaitingCall { call, question });
        return result;
    }
    let outcome = logged_outcome(context, &call.name, call.arguments.clone()).await;
    if outcome.is_ok() {
        tally.has_acted = true;
        tally.things_added += things_added_by(&call);
    }
    match outcome {
        Ok(ToolOutcome::Answer(text)) => answered(&call, &as_household_data(&text), false),
        Ok(ToolOutcome::UnknownTool) => answered(&call, NOT_OFFERED_HERE, true),
        Err(problem) => answered(&call, &problem.to_string(), true),
    }
}

pub fn as_household_data(text: &str) -> String {
    format!(
        "<household_data>{}</household_data>",
        text.replace("household_data>", "household data>")
    )
}
