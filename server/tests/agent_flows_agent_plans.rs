mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_post_a_thread_that_runs_on_the_api_key_once_its_person_allows() {
    let home = SeatsHome::with_claude_plan_and_key().await;

    let post_id = uses_once_allowed(
        &home.board.app,
        &home.board.sam,
        &home.board.household_id,
        &home.board.grok_key,
        (
            "post_message",
            json!({"title": "Quick", "text": "Notes", "agents_run_on": "api_key"}),
        ),
    )
    .await
    .field(&["id"]);

    assert_eq!(
        home.thread(&post_id).await["agents_run_on"],
        json!("api_key")
    );
}

#[tokio::test]
async fn an_agent_can_switch_a_thread_to_the_plan() {
    let home = SeatsHome::with_claude_plan_and_key().await;
    let post_id = home.tim_posts_running_on("Quick", "Notes", "api_key").await;

    home.board
        .grok_uses(
            "choose_how_agents_run",
            json!({"post_id": post_id, "agents_run_on": "subscription"}),
        )
        .await;

    assert_eq!(
        home.thread(&post_id).await["agents_run_on"],
        json!("subscription")
    );
}

#[tokio::test]
async fn an_agent_sees_which_plans_are_set_up_without_their_tokens() {
    let home = SeatsHome::with_claude_plan().await;

    let answer = home.board.grok_uses("list_agent_seats", json!({})).await;

    assert_eq!(
        answer.json()["subscriptions"][0]["way"],
        json!("claude_plan")
    );
    assert!(!answer.json().to_string().contains(&claude_fire_token()));
}

#[tokio::test]
async fn an_agent_must_wait_for_its_person_before_turning_on_paid_replies() {
    let home = SeatsHome::with_claude_plan_and_key().await;
    let post_id = home
        .tim_posts_running_on("Weekend plans", "Notes", "subscription")
        .await;

    let answer = home
        .board
        .claude_uses(
            "choose_how_agents_run",
            json!({"post_id": post_id, "agents_run_on": "api_key"}),
        )
        .await;

    let asks = asks_of(&home.board.tim, &home.board.household_id).await;
    assert!(answer.is_error);
    assert_eq!(
        home.thread(&post_id).await["agents_run_on"],
        json!("subscription")
    );
    assert_eq!(
        text_at(&asks[0], &["wants"]),
        "Claude wants to turn on paid replies in “Weekend plans”"
    );
}

#[tokio::test]
async fn an_agent_cannot_start_a_paid_thread_without_its_person() {
    let home = SeatsHome::with_claude_plan_and_key().await;

    let answer = home
        .board
        .grok_uses(
            "post_message",
            json!({"title": "Quick", "text": "Notes", "agents_run_on": "api_key"}),
        )
        .await;

    let threads = home.board.claude_uses("read_messages", json!({})).await;
    assert!(answer.is_error);
    assert!(!threads.text.contains("Quick"), "{}", threads.text);
}
