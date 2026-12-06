use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::team_feedback::model::BoardQuery;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdeaArguments {
    idea_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FeedbackArguments {
    feedback_id: String,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "read_ideas_board",
            "The public Coordinate ideas board: feedback people chose to show everyone, approved by the Coordinate team, with vote counts and whether the person you act for voted. No names or contact details.",
            json!({ "sort": { "type": "string", "enum": ["votes", "newest", "finished"], "description": "votes (the default) puts the most wanted first; finished lists ideas the team has done" } }),
            &[],
        ),
        tool(
            "vote_on_idea",
            "Vote for an idea on the board for the person you act for. Only when they asked. One vote per person; voting twice changes nothing.",
            json!({ "idea_id": { "type": "string" } }),
            &["idea_id"],
        ),
        tool(
            "take_back_vote",
            "Take back the vote of the person you act for on an idea.",
            json!({ "idea_id": { "type": "string" } }),
            &["idea_id"],
        ),
        tool(
            "take_feedback_off_board",
            "Take one piece of the person's own feedback off the public ideas board. The Coordinate team still has it.",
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
        "read_ideas_board" => as_text(
            &household
                .ideas_board(actor, parse::<BoardQuery>(arguments)?)
                .await?,
        ),
        "vote_on_idea" => {
            let idea = parse::<IdeaArguments>(arguments)?;
            as_text(&household.vote_on_idea(actor, &idea.idea_id, true).await?)
        }
        "take_back_vote" => {
            let idea = parse::<IdeaArguments>(arguments)?;
            as_text(&household.vote_on_idea(actor, &idea.idea_id, false).await?)
        }
        "take_feedback_off_board" => {
            let feedback = parse::<FeedbackArguments>(arguments)?;
            as_text(
                &household
                    .take_my_feedback_off_board(actor, &feedback.feedback_id)
                    .await?,
            )
        }
        _ => return super::notification_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}
