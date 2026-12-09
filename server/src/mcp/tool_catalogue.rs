use serde_json::{Value, json};

const PLACES: [&str; 4] = ["fridge", "freezer", "pantry", "house"];
const CADENCES: [&str; 5] = ["once", "daily", "weekly", "fortnightly", "monthly"];
use crate::shopping::aisles::Aisle;

const SHOPPING_SECTIONS: [&str; 2] = ["everyday", "meal_prep"];
const LOCAL_TIME: &str = "Local household time, like 2026-12-05T09:00:00";

pub fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required }
    })
}

fn item_fields() -> Value {
    json!({
        "name": { "type": "string" },
        "place": { "type": "string", "enum": PLACES },
        "quantity": { "type": "number", "exclusiveMinimum": 0, "description": "Defaults to 1. Must be above 0; 0.5 is half" },
        "unit": { "type": "string", "description": "Like L, kg, bag or pack" },
        "use_by": { "type": "string", "format": "date", "description": "Best-before or use-by date, YYYY-MM-DD" },
        "low_at": { "type": "number", "description": "Warn when the amount drops to this" }
    })
}

fn day_range() -> Value {
    json!({ "from": { "type": "string", "format": "date" }, "to": { "type": "string", "format": "date" } })
}

pub fn household_tools() -> Vec<Value> {
    let mut tools = chore_tools();
    tools.extend(inventory_tools());
    tools.extend(conversation_tools());
    tools.extend(super::people_and_feedback_tools::catalogue());
    tools.extend(super::ideas_board_tools::catalogue());
    tools.extend(super::notification_tools::catalogue());
    tools.extend(super::avatar_tools::catalogue());
    tools.extend(super::games_tools::catalogue());
    tools.extend(super::meal_prep_tools::catalogue());
    tools.extend(super::search_tools::catalogue());
    tools.extend(super::reservation_tools::catalogue());
    tools.extend(super::backup_tools::catalogue());
    tools.extend(super::shopping_aisle_tools::catalogue());
    tools.extend(super::clearing_tools::catalogue());
    tools.extend(super::household_catalogue::people_and_household_tools());
    tools.extend(super::household_catalogue::account_tools());
    tools.extend(super::trip_catalogue::household_trip_tools());
    tools.extend(super::help_tools::catalogue());
    tools.extend(super::version_tools::catalogue());
    tools.extend(super::agentic_messaging_tools::catalogue());
    tools.extend(super::agent_seat_tools::catalogue());
    tools.extend(super::agentic_setup_tools::catalogue());
    tools.extend(super::asking_first_tools::catalogue());
    tools
}

fn chore_tools() -> Vec<Value> {
    let chore_fields = json!({
        "title": { "type": "string" },
        "assignee": { "type": "string", "description": "A person's name, as listed by list_people" },
        "cadence": { "type": "string", "enum": CADENCES },
        "minutes": { "type": "integer", "minimum": 1 },
        "starts_at": { "type": "string", "description": LOCAL_TIME }
    });
    let mut change_fields = chore_fields.clone();
    change_fields["chore_id"] = json!({ "type": "string" });
    vec![
        tool(
            "who_am_i",
            "Who this key belongs to, and their calendar link.",
            json!({}),
            &[],
        ),
        tool("list_people", "Everyone in the home.", json!({}), &[]),
        tool(
            "list_chores",
            "Chores planned in a date range, plus chores not planned yet.",
            day_range(),
            &[],
        ),
        tool(
            "add_chore",
            "Add a chore, optionally giving it to someone at a time. It appears in their calendar. If they also want it in Todoist, use your Todoist tool too.",
            chore_fields,
            &["title"],
        ),
        tool(
            "change_chore",
            "Move, rename or hand over a chore.",
            change_fields,
            &["chore_id"],
        ),
        tool(
            "tick_off_chore",
            "Mark a chore done. Repeating chores move to their next time.",
            json!({ "chore_id": { "type": "string" } }),
            &["chore_id"],
        ),
        tool(
            "remove_chore",
            "Delete a chore that is no longer needed. It can be undone with undo_change.",
            json!({ "chore_id": { "type": "string" } }),
            &["chore_id"],
        ),
        tool(
            "fair_share",
            "How many chores and minutes each person has in a date range.",
            day_range(),
            &[],
        ),
    ]
}

fn inventory_tools() -> Vec<Value> {
    vec![
        tool(
            "list_inventory",
            "What is in the household inventory: the fridge, freezer, pantry or house.",
            json!({ "place": { "type": "string", "enum": PLACES } }),
            &[],
        ),
        tool(
            "add_item",
            "Add food or a household item.",
            item_fields(),
            &["name", "place"],
        ),
        tool(
            "add_items",
            "Add several items at once, for example everything you can see in a photo of the fridge or a receipt. Read best-before or use-by dates off the packaging when visible. Nothing is saved if any item is invalid.",
            json!({
                "items": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": item_fields(),
                        "required": ["name", "place"]
                    }
                }
            }),
            &["items"],
        ),
        tool(
            "change_amount",
            "Use up or top up an item by name, like change -3 for three eggs used.",
            json!({ "name": { "type": "string" }, "change": { "type": "number" } }),
            &["name", "change"],
        ),
        tool(
            "remove_item",
            "Remove an item by name, for example when it was thrown out. It can be undone with undo_change.",
            json!({ "name": { "type": "string" } }),
            &["name"],
        ),
        tool(
            "what_needs_attention",
            "Food to use soon and things running low.",
            json!({}),
            &[],
        ),
        tool(
            "list_shopping",
            "The shared shopping list, in the order you walk an Australian supermarket (fruit & veg first, dairy and frozen last); each entry has its aisle. It has two sections: everyday and meal_prep (ingredients for planned meals). Leave out section for both. Set by_aisle to get it grouped under aisle headings.",
            json!({ "section": { "type": "string", "enum": SHOPPING_SECTIONS }, "by_aisle": { "type": "boolean" } }),
            &[],
        ),
        tool(
            "add_to_shopping_list",
            "Add something to buy. Put ingredients for planned meals in the meal_prep section; everything else goes in everyday, the default. Every entry has an amount: quantity defaults to 1 and must be above 0. Coordinate picks its aisle (from what the household chose before, else a guess); give aisle only when you know better.",
            json!({ "name": { "type": "string" }, "quantity": { "type": "number", "exclusiveMinimum": 0, "description": "How many to buy. Defaults to 1; 0.5 is half" }, "unit": { "type": "string", "description": "Like g, kg, ml, L or pack. Leave empty for a count" }, "section": { "type": "string", "enum": SHOPPING_SECTIONS }, "aisle": { "type": "string", "enum": Aisle::CHOICES } }),
            &["name"],
        ),
        tool(
            "mark_bought",
            "Tick something off the shopping list.",
            json!({ "entry_id": { "type": "string" } }),
            &["entry_id"],
        ),
    ]
}

fn conversation_tools() -> Vec<Value> {
    vec![
        tool(
            "post_conversation_note",
            "Post a transcript (for example from a voice note) and your summary to the dashboard inbox. Post it before making the changes it describes.",
            json!({ "transcript": { "type": "string" }, "summary": { "type": "string" } }),
            &["transcript"],
        ),
        tool(
            "recent_changes",
            "The latest changes anyone made, newest first.",
            json!({}),
            &[],
        ),
        tool(
            "undo_change",
            "Undo one change from recent_changes, or every change a clear or delete returned (pass its change_ids).",
            json!({
                "change_id": { "type": "string" },
                "change_ids": { "type": "array", "items": { "type": "string" }, "minItems": 1 }
            }),
            &[],
        ),
    ]
}
