use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::reservations::requests::{SavingChoice, SavingDraft, SavingUse};

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "reserve_item",
            "Save some of an inventory item for a person and a purpose, so nobody else is told it's free (\"1 lemon for Sam's lemon tart on Saturday\"). Only what isn't already saved can be taken: if part is free it saves that and says short_by (how much to buy); if none is free it's refused and names who saved it, so the people can sort it out. quantity is required: if the person didn't say how much, ask them (a refusal says how much is free). Give it in the item's unit; a unit that can't be compared is refused.",
            json!({
                "name": { "type": "string" },
                "quantity": { "type": "number", "exclusiveMinimum": 0, "description": "Halves are fine, like 0.5 for half a lemon" },
                "unit": { "type": "string", "description": "Like g, kg, ml or L. Leave empty for a count" },
                "purpose": { "type": "string", "description": "What it's for, like lemon tart" },
                "needed_by": { "type": "string", "format": "date", "description": "Optional YYYY-MM-DD. After this day it stops being saved" },
                "for_person": { "type": "string", "description": "Optional. Someone else in the household; defaults to the person you act for" }
            }),
            &["name", "quantity", "purpose"],
        ),
        tool(
            "list_reservations",
            "Everything saved in the inventory: what, how much, by whom and what for. Meal plan savings are in read_meal_plans.",
            json!({}),
            &[],
        ),
        tool(
            "use_reservation",
            "Mark a saving used: takes that much out of the inventory and ends the saving. Give quantity (in the item's unit) if only part was used; the rest stays saved.",
            json!({ "reservation_id": { "type": "string" }, "quantity": { "type": "number", "exclusiveMinimum": 0 } }),
            &["reservation_id"],
        ),
        tool(
            "release_reservation",
            "Free a saving without using it, so others can have it. Anyone in the household can free one: say who it belonged to. Undo with undo_change.",
            json!({ "reservation_id": { "type": "string" } }),
            &["reservation_id"],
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
        "reserve_item" => as_text(
            &household
                .reserve_item(actor, parse::<SavingDraft>(arguments)?)
                .await?,
        ),
        "list_reservations" => as_text(&household.list_reservations().await?),
        "use_reservation" => {
            household
                .use_reservation(actor, parse::<SavingUse>(arguments)?)
                .await?;
            "Used. It's out of the inventory.".to_string()
        }
        "release_reservation" => {
            let choice: SavingChoice = parse(arguments)?;
            household
                .release_reservation(actor, &choice.reservation_id)
                .await?;
            "Freed. Anyone can use it now.".to_string()
        }
        _ => return super::backup_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}
