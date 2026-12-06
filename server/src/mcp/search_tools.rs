use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::search::model::SearchRequest;

const SEARCH_KINDS: [&str; 7] = [
    "item",
    "shopping",
    "chore",
    "meal_plan",
    "meal",
    "note",
    "person",
];

pub fn catalogue() -> Vec<Value> {
    vec![tool(
        "search",
        "Find anything at home by name, forgiving typos, plurals and other names for the same food (capsicum and bell pepper, coriander and cilantro): inventory, shopping list, chores, meal plans and dishes, notes and people. Best match first. closeness is exact (the same thing), close (every word found) or fuzzy (a typo away). Search before adding anything: if an exact or close match is already there, change that one instead of adding a duplicate, and ask the person when only a fuzzy match is found.",
        json!({
            "query": { "type": "string", "description": "What to look for, like lemons" },
            "kinds": { "type": "array", "items": { "type": "string", "enum": SEARCH_KINDS }, "description": "Optional. Only these kinds; leave out to search everything" }
        }),
        &["query"],
    )]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    match tool_name {
        "search" => Ok(ToolOutcome::Answer(as_text(
            &household.search(parse::<SearchRequest>(arguments)?).await?,
        ))),
        _ => super::reservation_tools::call(household, actor, tool_name, arguments).await,
    }
}
