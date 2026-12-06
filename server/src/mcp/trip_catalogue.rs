use serde_json::{Value, json};

use super::tool_catalogue::tool;

const COLOURS: [&str; 4] = ["salmon", "butter", "pink", "sky"];
const LISTS: [&str; 5] = ["plans", "costs", "payments", "packing", "ideas"];
const DAY: &str = "YYYY-MM-DD";
const PERSON: &str = "A person on the trip: their id or first name, as read_trip lists them";

fn on_trip(mut properties: Value, for_guests: bool) -> Value {
    if !for_guests {
        properties["trip_id"] = json!({ "type": "string", "description": "From list_trips" });
    }
    properties
}

fn needed<'name>(required: &[&'name str], for_guests: bool) -> Vec<&'name str> {
    let mut names = required.to_vec();
    if !for_guests {
        names.push("trip_id");
    }
    names
}

fn trip_tool(
    name: &str,
    description: &str,
    properties: Value,
    required: &[&str],
    for_guests: bool,
) -> Value {
    tool(
        name,
        description,
        on_trip(properties, for_guests),
        &needed(required, for_guests),
    )
}

pub fn trip_fields() -> Value {
    json!({
        "name": { "type": "string" },
        "place": { "type": "string" },
        "starts_on": { "type": "string", "format": "date", "description": DAY },
        "ends_on": { "type": "string", "format": "date", "description": "Optional for one-day events" },
        "colour": { "type": "string", "enum": COLOURS }
    })
}

pub fn shared_trip_tools(for_guests: bool) -> Vec<Value> {
    vec![
        trip_tool(
            "read_trip",
            "The whole trip: people, each day's plans, costs with who owes who, packing and ideas with votes.",
            json!({}),
            &[],
            for_guests,
        ),
        trip_tool(
            "add_trip_plan",
            "Put something on a day of the trip. A cost given here is also added to costs, paid by you and shared by everyone.",
            json!({
                "day": { "type": "string", "format": "date", "description": DAY },
                "time": { "type": "string", "description": "24-hour HH:MM, optional" },
                "title": { "type": "string" },
                "detail": { "type": "string", "description": "Where, booking reference or notes" },
                "is_booked": { "type": "boolean" },
                "cost": { "type": "number", "minimum": 0, "description": "In the trip's currency" }
            }),
            &["day", "title"],
            for_guests,
        ),
        trip_tool(
            "mark_trip_plan_booked",
            "Mark a plan as booked, or not.",
            json!({ "plan_id": { "type": "string" }, "is_booked": { "type": "boolean" } }),
            &["plan_id", "is_booked"],
            for_guests,
        ),
        trip_tool(
            "add_trip_cost",
            "Add something someone paid for. It is split evenly, to the cent, between the people sharing it (everyone by default).",
            json!({
                "what": { "type": "string" },
                "amount": { "type": "number", "minimum": 0, "description": "In the trip's currency, like 240.50" },
                "paid_by": { "type": "string", "description": PERSON },
                "shared_by": { "type": "array", "items": { "type": "string" }, "description": "People sharing it; everyone still on the trip if left out" }
            }),
            &["what", "amount"],
            for_guests,
        ),
        trip_tool(
            "add_trip_payment",
            "Record someone paying someone back, for example from read_trip's settle_up.",
            json!({
                "from": { "type": "string", "description": PERSON },
                "to": { "type": "string", "description": PERSON },
                "amount": { "type": "number", "minimum": 0 }
            }),
            &["from", "to", "amount"],
            for_guests,
        ),
        trip_tool(
            "add_trip_packing",
            "Add something to bring, optionally someone's job.",
            json!({ "name": { "type": "string" }, "bringer": { "type": "string", "description": PERSON } }),
            &["name"],
            for_guests,
        ),
        trip_tool(
            "tick_trip_packing",
            "Tick a packing item as packed, or untick it.",
            json!({ "item_id": { "type": "string" }, "is_packed": { "type": "boolean" } }),
            &["item_id", "is_packed"],
            for_guests,
        ),
        trip_tool(
            "add_trip_idea",
            "Drop an idea for everyone to vote on.",
            json!({ "title": { "type": "string" }, "detail": { "type": "string" } }),
            &["title"],
            for_guests,
        ),
        trip_tool(
            "vote_for_trip_idea",
            "Heart an idea for the person you act for. is_voting false takes the vote back.",
            json!({ "idea_id": { "type": "string" }, "is_voting": { "type": "boolean" } }),
            &["idea_id"],
            for_guests,
        ),
        trip_tool(
            "put_trip_idea_on_a_day",
            "Move an idea onto a day of the plan.",
            json!({ "idea_id": { "type": "string" }, "day": { "type": "string", "format": "date" }, "time": { "type": "string" } }),
            &["idea_id", "day"],
            for_guests,
        ),
        trip_tool(
            "remove_from_trip",
            "Remove a plan, cost, payment, packing item or idea. Returns it, so put_back_on_trip can undo.",
            json!({ "list": { "type": "string", "enum": LISTS }, "entry_id": { "type": "string" } }),
            &["list", "entry_id"],
            for_guests,
        ),
        trip_tool(
            "put_back_on_trip",
            "Undo a recent remove_from_trip by passing back exactly what it returned.",
            json!({ "entry": { "type": "object" } }),
            &["entry"],
            for_guests,
        ),
    ]
}

pub fn household_trip_tools() -> Vec<Value> {
    let mut tools = vec![
        tool(
            "list_trips",
            "The home's trips and events, soonest first, with a countdown.",
            json!({}),
            &[],
        ),
        tool(
            "start_trip",
            "Start a trip or event: a weekend away, a birthday, a wedding. Everyone in the home is on it.",
            trip_fields(),
            &["name", "starts_on"],
        ),
        trip_tool(
            "change_trip",
            "Rename the trip or change its place, dates or colour.",
            trip_fields(),
            &[],
            false,
        ),
        trip_tool(
            "delete_trip",
            "Delete the trip, with everything planned on it and its guests' access.",
            json!({}),
            &[],
            false,
        ),
        trip_tool(
            "trip_invite_link",
            "Turn on the trip's invite link for people outside the home. They join with just a name and see only this trip. Returns link_path; add it to the site address.",
            json!({}),
            &[],
            false,
        ),
        trip_tool(
            "stop_trip_invite_link",
            "Turn the invite link off. Guests already in stay.",
            json!({}),
            &[],
            false,
        ),
        trip_tool(
            "remove_trip_guest",
            "Take a guest off the trip. Their access stops at once; their costs stay.",
            json!({ "guest_id": { "type": "string" } }),
            &["guest_id"],
            false,
        ),
    ];
    tools.extend(shared_trip_tools(false));
    tools
}

pub const GUEST_INSTRUCTIONS: &str = "Coordinate is where a group plans a trip or event together. You act for one guest on one trip: read it with read_trip, then add plans, costs, packing and ideas. Everyone on the trip sees changes straight away.";
