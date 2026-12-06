mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

#[tokio::test]
async fn removing_something_waits_for_your_tap_and_changes_nothing_until_then() {
    let talk = TalkHome::with_claude_linked().await;
    talk.as_alex("POST", "/api/items", Some(milk())).await;
    talk.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    talk.ai.will_say("Shall I remove the milk?");

    let reply = talk.alex_says("Throw out the milk").await;

    assert_eq!(
        (
            reply.body["reply"]["waiting_change"]["question"].clone(),
            talk.fridge().await.as_array().map(Vec::len)
        ),
        (json!("Remove Milk from the inventory?"), Some(1))
    );
}

#[tokio::test]
async fn tapping_yes_on_a_waiting_change_makes_it() {
    let talk = TalkHome::with_claude_linked().await;
    talk.as_alex("POST", "/api/items", Some(milk())).await;
    talk.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    let reply = talk.alex_says("Throw out the milk").await;
    let waiting_id = text_at(&reply.body, &["reply", "waiting_change", "id"]);

    let confirmed = talk
        .as_alex("POST", &format!("/api/talk/waiting/{waiting_id}/yes"), None)
        .await;

    assert_eq!(
        (
            confirmed.status,
            talk.fridge().await.as_array().map(Vec::len)
        ),
        (StatusCode::OK, Some(0))
    );
}

#[tokio::test]
async fn tapping_not_now_leaves_things_as_they_were() {
    let talk = TalkHome::with_claude_linked().await;
    talk.as_alex("POST", "/api/items", Some(milk())).await;
    talk.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    let reply = talk.alex_says("Throw out the milk").await;
    let waiting_id = text_at(&reply.body, &["reply", "waiting_change", "id"]);

    talk.as_alex("POST", &format!("/api/talk/waiting/{waiting_id}/no"), None)
        .await;
    let again = talk
        .as_alex("POST", &format!("/api/talk/waiting/{waiting_id}/yes"), None)
        .await;

    assert_eq!(
        (again.status, talk.fridge().await.as_array().map(Vec::len)),
        (StatusCode::NOT_FOUND, Some(1))
    );
}

#[tokio::test]
async fn your_partner_cannot_tap_yes_on_your_waiting_change() {
    let talk = TalkHome::with_claude_linked().await;
    talk.as_alex("POST", "/api/items", Some(milk())).await;
    talk.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    let reply = talk.alex_says("Throw out the milk").await;
    let waiting_id = text_at(&reply.body, &["reply", "waiting_change", "id"]);

    let sams_tap = talk
        .as_sam("POST", &format!("/api/talk/waiting/{waiting_id}/yes"), None)
        .await;

    assert_eq!(sams_tap.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn adding_more_than_five_things_at_once_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    let six_things: Vec<Value> = ["Eggs", "Milk", "Bread", "Rice", "Apples", "Tea"]
        .iter()
        .map(|name| json!({"name": name, "place": "pantry"}))
        .collect();
    talk.ai
        .will_use_tool("add_items", json!({"items": six_things}));

    let reply = talk.alex_says("Add the shopping haul").await;

    assert_eq!(
        reply.body["reply"]["waiting_change"]["question"],
        json!("Add 6 things to the inventory?")
    );
}

