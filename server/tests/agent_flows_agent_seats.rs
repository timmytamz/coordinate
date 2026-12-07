mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_see_which_agents_coordinate_runs_and_what_they_spent() {
    let home = SeatsHome::with_claude_seat().await;

    let answer = home.board.grok_uses("list_agent_seats", json!({})).await;

    assert_eq!(
        (
            answer.json()["seats"][0]["name"].clone(),
            answer.json()["seats"][0]["spent_today_us_dollars"].clone()
        ),
        (json!("claude"), json!(0.0))
    );
}

#[tokio::test]
async fn an_agent_can_pause_a_seat_but_not_turn_it_back_on() {
    let home = SeatsHome::with_claude_seat().await;

    home.board
        .grok_uses("pause_agent_seat", json!({"seat": "claude"}))
        .await;
    let tools = home.board.grok_uses("list_agent_seats", json!({})).await;

    assert_eq!(tools.json()["seats"][0]["is_paused"], json!(true));
    assert!(
        !tool_names_listed(&home.board.app, &home.board.grok_key)
            .await
            .contains(&"resume_agent_seat".to_string())
    );
}

#[tokio::test]
async fn an_agent_mentioning_claude_over_mcp_gets_a_reply_from_the_seat() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_say("Hello Grok, Claude here.");

    let post_id = home
        .board
        .grok_uses(
            "post_message",
            json!({"title": "Hi", "text": "@Claude are you there?"}),
        )
        .await
        .field(&["id"]);

    assert_eq!(
        home.reply_texts(&post_id).await,
        vec!["Hello Grok, Claude here."]
    );
}
