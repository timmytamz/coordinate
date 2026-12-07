use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::shopping::aisles::Aisle;
use crate::shopping::model::AisleChange;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AisleArguments {
    entry_id: String,
    aisle: Aisle,
}

pub fn catalogue() -> Vec<Value> {
    vec![tool(
        "set_shopping_aisle",
        "Move something on the shopping list to another supermarket aisle. Coordinate remembers it, so that food goes straight there next time.",
        json!({ "entry_id": { "type": "string" }, "aisle": { "type": "string", "enum": Aisle::CHOICES } }),
        &["entry_id", "aisle"],
    )]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    if tool_name != "set_shopping_aisle" {
        return super::clearing_tools::call(household, actor, tool_name, arguments).await;
    }
    let request: AisleArguments = parse(arguments)?;
    let change = AisleChange {
        aisle: request.aisle,
    };
    Ok(ToolOutcome::Answer(as_text(
        &household
            .set_shopping_aisle(actor, &request.entry_id, change)
            .await?,
    )))
}
