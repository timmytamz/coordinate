use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::inventory::model::Place;
use crate::inventory::requests::{ItemChanges, PlaceChoice};
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::nullable::set_or_cleared;
use crate::shopping::model::SectionChoice;

const PLACES: [&str; 4] = ["fridge", "freezer", "pantry", "house"];
const SECTIONS: [&str; 2] = ["everyday", "meal_prep"];
const UNDO_HINT: &str = "Returns change_ids: pass them to undo_change to put it all back.";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemChangeArguments {
    item_id: Option<String>,
    name: Option<String>,
    new_name: Option<String>,
    place: Option<Place>,
    unit: Option<String>,
    #[serde(default, deserialize_with = "set_or_cleared")]
    use_by: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "set_or_cleared")]
    low_at: Option<Option<f64>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryChoice {
    entry_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct NoteChoice {
    note_id: Option<String>,
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "change_item",
            "Edit an inventory item: rename it (new_name), move it (place, like fridge to freezer), or change its unit, use_by or low_at (null clears a date or warning). Find it by item_id or name. Change amounts with change_amount.",
            json!({
                "item_id": { "type": "string" },
                "name": { "type": "string", "description": "The item's current name, if you don't have item_id" },
                "new_name": { "type": "string" },
                "place": { "type": "string", "enum": PLACES },
                "unit": { "type": "string" },
                "use_by": { "type": ["string", "null"], "format": "date" },
                "low_at": { "type": ["number", "null"], "minimum": 0 }
            }),
            &[],
        ),
        tool(
            "clear_place",
            &format!(
                "Remove everything in one place: the fridge, freezer, pantry or house. {UNDO_HINT}"
            ),
            json!({ "place": { "type": "string", "enum": PLACES } }),
            &["place"],
        ),
        tool(
            "remove_from_shopping_list",
            &format!("Take one thing off the shopping list without marking it bought. {UNDO_HINT}"),
            json!({ "entry_id": { "type": "string" } }),
            &["entry_id"],
        ),
        tool(
            "clear_shopping_list",
            &format!(
                "Take everything still to buy off the shopping list: one section, or both when section is left out. Nothing is counted as bought. {UNDO_HINT}"
            ),
            json!({ "section": { "type": "string", "enum": SECTIONS } }),
            &[],
        ),
        tool(
            "clear_agent_notes",
            &format!(
                "Clear notes from agents off the dashboard: one note by note_id (from read_inbox), or every note when it is left out. {UNDO_HINT}"
            ),
            json!({ "note_id": { "type": "string" } }),
            &[],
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
        "change_item" => change_item(household, actor, parse(arguments)?).await?,
        "clear_place" => as_text(
            &household
                .clear_place(actor, parse::<PlaceChoice>(arguments)?.place)
                .await?,
        ),
        "remove_from_shopping_list" => as_text(
            &household
                .remove_from_shopping_list(actor, &parse::<EntryChoice>(arguments)?.entry_id)
                .await?,
        ),
        "clear_shopping_list" => as_text(
            &household
                .clear_shopping_list(actor, parse::<SectionChoice>(arguments)?.section)
                .await?,
        ),
        "clear_agent_notes" => {
            let choice: NoteChoice = parse(arguments)?;
            as_text(
                &household
                    .clear_agent_notes(actor, choice.note_id.as_deref())
                    .await?,
            )
        }
        _ => {
            return super::agentic_messaging_tools::call(household, actor, tool_name, arguments)
                .await;
        }
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn change_item(
    household: &Household,
    actor: &Actor,
    request: ItemChangeArguments,
) -> HouseholdResult<String> {
    let item_id = match (request.item_id, &request.name) {
        (Some(item_id), _) => item_id,
        (None, Some(name)) => household.item_named(name).await?.id,
        (None, None) => return invalid("Give item_id, or the item's name."),
    };
    let changes = ItemChanges {
        name: request.new_name,
        place: request.place,
        unit: request.unit,
        use_by: request.use_by,
        low_at: request.low_at,
    };
    Ok(as_text(
        &household.change_item(actor, &item_id, changes).await?,
    ))
}
