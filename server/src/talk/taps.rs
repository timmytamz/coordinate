use serde_json::Value;

use super::model::ToolCall;

const MOST_ADDED_WITHOUT_A_TAP: usize = 5;

const NOT_FOR_TALK: [&str; 32] = [
    "delete_household",
    "leave_household",
    "join_household",
    "start_household",
    "remove_person",
    "make_owner",
    "make_join_code",
    "invite_link",
    "stop_invite_link",
    "rename_household",
    "replace_my_key",
    "restore_backup",
    "download_backup",
    "download_spreadsheet",
    "manage_billing",
    "start_checkout",
    "read_billing",
    "read_event_log",
    "server_region_advice",
    "delete_feedback",
    "rename_agent",
    "set_agent_avatar",
    "list_my_households",
    "read_inbox",
    "read_privacy_and_security",
    "read_shared_feedback",
    "update_shared_feedback",
    "share_feedback_with_team",
    "trip_invite_link",
    "stop_trip_invite_link",
    "vote_on_idea",
    "read_ideas_board",
];

pub fn is_offered_in_talk(tool_name: &str) -> bool {
    !NOT_FOR_TALK.contains(&tool_name)
}

fn text_of<'call>(arguments: &'call Value, field: &str) -> &'call str {
    arguments[field].as_str().unwrap_or("it")
}

pub fn question_before(call: &ToolCall, added_this_turn: usize) -> Option<String> {
    let arguments = &call.arguments;
    match call.name.as_str() {
        "remove_item" => Some(format!(
            "Remove {} from the inventory?",
            text_of(arguments, "name")
        )),
        "remove_chore" => Some("Remove that chore for everyone?".into()),
        "cancel_meal_plan" => Some("Cancel that meal plan?".into()),
        "clear_place" => Some(format!(
            "Clear everything in the {}?",
            text_of(arguments, "place")
        )),
        "clear_shopping_list" => Some("Clear the shopping list?".into()),
        "remove_from_shopping_list" => Some("Take that off the shopping list?".into()),
        "clear_agent_notes" => Some("Clear notes from your agents?".into()),
        "cancel_reminder" => Some("Cancel that reminder?".into()),
        "ping_someone" => Some(format!(
            "Ping {} now: “{}”?",
            text_of(arguments, "person"),
            text_of(arguments, "message")
        )),
        "undo_change" => Some("Undo that change?".into()),
        "delete_trip" => Some("Delete that trip for everyone?".into()),
        "remove_trip_guest" => Some("Remove that guest from the trip?".into()),
        "remove_from_trip" => Some("Take that off the trip?".into()),
        "add_items" => many_things(arguments, added_this_turn),
        "add_item" => (added_this_turn >= MOST_ADDED_WITHOUT_A_TAP)
            .then(|| format!("Add {} to the inventory too?", text_of(arguments, "name"))),
        _ => None,
    }
}

pub fn things_added_by(call: &ToolCall) -> usize {
    match call.name.as_str() {
        "add_item" => 1,
        "add_items" => call.arguments["items"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0),
        _ => 0,
    }
}

fn many_things(arguments: &Value, added_this_turn: usize) -> Option<String> {
    let count = arguments["items"].as_array().map(Vec::len).unwrap_or(0);
    let more = if added_this_turn > 0 { " more" } else { "" };
    (added_this_turn + count > MOST_ADDED_WITHOUT_A_TAP)
        .then(|| format!("Add {count}{more} things to the inventory?"))
}
