mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn clearing_the_fridge_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai
        .will_use_tool("clear_place", json!({"place": "fridge"}));
    talk.ai.will_say("Shall I clear it?");

    let reply = talk.alex_says("Clear out the fridge").await;

    assert_eq!(
        reply.body["reply"]["waiting_change"]["question"],
        json!("Clear everything in the fridge?")
    );
}

#[tokio::test]
async fn clearing_the_shopping_list_waits_for_your_tap() {
    let talk = TalkHome::with_claude_linked().await;
    talk.ai.will_use_tool("clear_shopping_list", json!({}));
    talk.ai.will_say("Shall I clear it?");

    let reply = talk.alex_says("Clear the shopping list").await;

    assert_eq!(
        reply.body["reply"]["waiting_change"]["question"],
        json!("Clear the shopping list?")
    );
}
