use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::agents::model::AgentRename;
use crate::feedback::model::{FeedbackDraft, SharingRequest};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

#[derive(Debug, Deserialize)]
struct FeedbackArguments {
    feedback_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SharingArguments {
    feedback_id: String,
    #[serde(default)]
    reply_email: Option<String>,
    #[serde(default)]
    show_on_board: bool,
}

const SHARING_RULE: &str = "Only when the person asked for this piece to go to the Coordinate team. It sends just the kind, the words, the app version and a reply email they typed, never their name or account email.";

const BOARD_RULE: &str = "Also ask to show it on the public ideas board where anyone can read and vote, without their name, once the Coordinate team approves it. Only when the person asked; needs share_with_team.";

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_inbox",
            "The latest conversation notes agents posted to the dashboard inbox, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "list_agents",
            "The AI agents working in this household: each one's name, the person it works for, and whether it's yours.",
            json!({}),
            &[],
        ),
        tool(
            "rename_agent",
            "Give one of your own agents a new name. It shows on every change that agent made, past and future.",
            json!({
                "agent": { "type": "string", "description": "The agent's current name" },
                "name": { "type": "string", "maxLength": 60 }
            }),
            &["agent", "name"],
        ),
        tool(
            "send_feedback",
            "Send feedback about Coordinate for the person you act for. It's saved in this home and only they can see it here. Leave out passwords, keys and other people's private details.",
            json!({
                "kind": { "type": "string", "enum": ["idea", "broken", "praise"] },
                "message": { "type": "string", "maxLength": 2000 },
                "share_with_team": { "type": "boolean", "description": format!("Also send it to the Coordinate team. {SHARING_RULE}") },
                "reply_email": { "type": "string", "description": "Optional, only with share_with_team, only an email the person gave for a reply" },
                "show_on_board": { "type": "boolean", "description": BOARD_RULE }
            }),
            &["kind", "message"],
        ),
        tool(
            "share_feedback_with_team",
            &format!(
                "Send one piece of the person's earlier feedback to the Coordinate team, or try again if the team couldn't be reached. {SHARING_RULE}"
            ),
            json!({
                "feedback_id": { "type": "string" },
                "reply_email": { "type": "string", "description": "Optional, only an email the person gave for a reply" },
                "show_on_board": { "type": "boolean", "description": BOARD_RULE }
            }),
            &["feedback_id"],
        ),
        tool(
            "list_my_feedback",
            "Feedback the person you act for has sent, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "read_privacy_and_security",
            "The person's own privacy and security: whether two-step sign-in is on, backup codes left, the devices they're signed in on, and the last 30 days of security activity. Read only: changes happen in the browser.",
            json!({}),
            &[],
        ),
        tool(
            "delete_feedback",
            "Delete one piece of the person's own feedback, for good. If it was sent to the Coordinate team, their copy is deleted too.",
            json!({ "feedback_id": { "type": "string" } }),
            &["feedback_id"],
        ),
    ]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "read_inbox" => as_text(&household.notes().await?),
        "list_agents" => as_text(&household.agents(actor).await?),
        "rename_agent" => {
            household
                .rename_agent(actor, parse::<AgentRename>(arguments)?)
                .await?;
            "Renamed.".to_string()
        }
        "send_feedback" => as_text(
            &household
                .send_feedback(actor, parse::<FeedbackDraft>(arguments)?)
                .await?,
        ),
        "share_feedback_with_team" => {
            let sharing = parse::<SharingArguments>(arguments)?;
            let request = SharingRequest {
                reply_email: sharing.reply_email,
                show_on_board: sharing.show_on_board,
            };
            as_text(
                &household
                    .share_my_feedback(actor, &sharing.feedback_id, request)
                    .await?,
            )
        }
        "list_my_feedback" => as_text(&household.my_feedback(actor).await?),
        "read_privacy_and_security" => as_text(&household.privacy_for_agents(actor).await?),
        "delete_feedback" => {
            household
                .delete_my_feedback(actor, &parse::<FeedbackArguments>(arguments)?.feedback_id)
                .await?;
            "Deleted.".to_string()
        }
        _ => {
            return super::ideas_board_tools::call(household, actor, tool_name, arguments).await;
        }
    };
    Ok(ToolOutcome::Answer(answer))
}
