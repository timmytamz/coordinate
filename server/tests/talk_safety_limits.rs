mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

async fn milk_removal_waiting(talk: &TalkHome) -> String {
    talk.as_alex("POST", "/api/items", Some(milk())).await;
    talk.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    talk.ai.will_say("Shall I remove the milk?");
    let reply = talk.alex_says("Throw out the milk").await;
    text_at(&reply.body, &["reply", "waiting_change", "id"])
}

fn things(names: &[&str]) -> Value {
    json!({"items": names.iter().map(|name| json!({"name": name, "place": "pantry"})).collect::<Vec<_>>()})
}

#[tokio::test]
async fn your_privacy_and_security_details_are_never_offered_to_your_ai() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai.will_say("Hi");

    talk.alex_says("Hello").await;

    assert!(
        !tool_names_offered(&talk.ai.last_body())
            .contains(&"read_privacy_and_security".to_string())
    );
}

#[tokio::test]
async fn a_change_left_waiting_for_more_than_a_day_can_no_longer_be_tapped() {
    let talk = TalkHome::with_claude_linked().await;
    let waiting_id = milk_removal_waiting(&talk).await;
    talk.clock.move_on(chrono::Duration::hours(25));

    let tap = talk
        .as_alex("POST", &format!("/api/talk/waiting/{waiting_id}/yes"), None)
        .await;

    assert_eq!(
        (tap.status, talk.fridge().await.as_array().map(Vec::len)),
        (StatusCode::NOT_FOUND, Some(1))
    );
}

#[tokio::test]
async fn clearing_your_chats_also_drops_changes_waiting_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    let waiting_id = milk_removal_waiting(&talk).await;
    talk.as_alex("DELETE", "/api/talk/chats", None).await;

    let tap = talk
        .as_alex("POST", &format!("/api/talk/waiting/{waiting_id}/yes"), None)
        .await;

    assert_eq!(tap.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_tap_that_could_not_be_done_can_be_tried_again() {
    let talk = TalkHome::with_claude_linked().await;
    let waiting_id = milk_removal_waiting(&talk).await;
    let milk_id = talk.fridge().await[0]["id"]
        .as_str()
        .expect("milk id")
        .to_string();
    talk.as_alex("DELETE", &format!("/api/items/{milk_id}"), None)
        .await;
    let tap = format!("/api/talk/waiting/{waiting_id}/yes");
    talk.as_alex("POST", &tap, None).await;
    talk.as_alex("POST", "/api/items", Some(milk())).await;

    let again = talk.as_alex("POST", &tap, None).await;

    assert_eq!(
        (again.status, talk.fridge().await.as_array().map(Vec::len)),
        (StatusCode::OK, Some(0))
    );
}

#[tokio::test]
async fn adding_more_than_five_things_over_several_steps_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai.will_use_tool(
        "add_items",
        things(&["Eggs", "Milk", "Bread", "Rice", "Apples"]),
    );
    talk.ai
        .will_use_tool("add_item", json!({"name": "Tea", "place": "pantry"}));
    talk.ai.will_say("Added the haul.");

    let reply = talk.alex_says("Add the shopping haul").await;

    assert_eq!(
        (
            reply.body["reply"]["waiting_change"]["question"].clone(),
            talk.fridge().await.as_array().map(Vec::len)
        ),
        (json!("Add Tea to the inventory too?"), Some(5))
    );
}

#[tokio::test]
async fn undoing_a_change_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai
        .will_use_tool("undo_change", json!({"change_id": "activity-1"}));
    talk.ai.will_say("Shall I undo it?");

    let reply = talk.alex_says("Undo the last thing").await;

    assert_eq!(
        reply.body["reply"]["waiting_change"]["question"],
        json!("Undo that change?")
    );
}

#[tokio::test]
async fn when_your_ai_stops_answering_partway_what_it_already_did_is_kept_with_undo() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai.will_use_tool("add_item", milk());
    talk.ai.will_be_unreachable();

    let reply = talk.alex_says("Add milk").await;

    assert_eq!(
        (
            reply.status,
            reply.body["reply"]["changes"].as_array().map(Vec::len),
            reply.body["reply"]["text"].clone()
        ),
        (
            StatusCode::OK,
            Some(1),
            json!("Your AI stopped answering partway. What it already did is listed with Undo.")
        )
    );
}

#[tokio::test]
async fn deleting_a_trip_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai
        .will_use_tool("delete_trip", json!({"trip_id": "trip-1"}));
    talk.ai.will_say("Shall I delete it?");

    let reply = talk.alex_says("Delete the beach trip").await;

    assert_eq!(
        reply.body["reply"]["waiting_change"]["question"],
        json!("Delete that trip for everyone?")
    );
}

#[tokio::test]
async fn trip_invite_links_and_the_ideas_board_are_never_offered_to_your_ai() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai.will_say("Hi");

    talk.alex_says("Hello").await;
    let offered = tool_names_offered(&talk.ai.last_body());

    assert_eq!(
        [
            "trip_invite_link",
            "stop_trip_invite_link",
            "vote_on_idea",
            "read_ideas_board"
        ]
        .iter()
        .filter(|tool| offered.contains(&tool.to_string()))
        .count(),
        0
    );
}
