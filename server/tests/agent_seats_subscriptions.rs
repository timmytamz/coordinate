mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn setting_up_claudes_plan_sends_one_test_wake_to_the_scheduled_task() {
    let home = SeatsHome::set_up().await;

    let reply = home
        .tim_sets_up_subscription("claude", a_claude_wake_link())
        .await;
    let ask = home.ai.last_ask();

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        (ask.address.clone(), ask.header("authorization")),
        (
            CLAUDE_FIRE_ADDRESS.to_string(),
            Some(format!("Bearer {}", claude_fire_token()))
        )
    );
    assert_eq!(
        ask.header("anthropic-beta"),
        Some("experimental-cc-routine-2026-04-01".to_string())
    );
}

#[tokio::test]
async fn the_plan_shows_as_set_up_but_its_token_is_never_shown_again() {
    let home = SeatsHome::with_claude_plan().await;

    let seats = home.seats().await;
    let subscription = home.subscription("claude").await;

    assert_eq!(
        (
            subscription["way"].clone(),
            subscription["is_yours"].clone()
        ),
        (json!("claude_plan"), json!(true))
    );
    assert!(!seats.to_string().contains(&claude_fire_token()));
}

#[tokio::test]
async fn a_wake_link_that_is_not_an_anthropic_scheduled_task_is_refused() {
    let home = SeatsHome::set_up().await;

    let reply = home
        .tim_sets_up_subscription(
            "claude",
            json!({"fire_address": "https://example.com/fire", "fire_token": claude_fire_token()}),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(home.subscription("claude").await, serde_json::Value::Null);
}

#[tokio::test]
async fn a_wake_link_whose_test_wake_is_refused_is_not_saved() {
    let home = SeatsHome::set_up().await;
    home.ai.will_answer(401, json!({"error": "unauthorized"}));

    let reply = home
        .board
        .tim_sends(
            "PUT",
            "/api/agent-seats/claude/subscription",
            Some(a_claude_wake_link()),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(home.subscription("claude").await, serde_json::Value::Null);
}

#[tokio::test]
async fn setting_up_grok_sends_a_test_email_through_resend_to_the_address_grok_watches() {
    let home = SeatsHome::set_up().await;

    home.tim_sets_up_subscription("grok", a_grok_wake_email())
        .await;
    let ask = home.ai.last_ask();
    let body = home.ai.last_body();

    assert_eq!(
        (ask.address.clone(), body["to"].clone()),
        (
            "https://api.resend.com/emails".to_string(),
            json!([GROK_WATCHES])
        )
    );
    assert_eq!(
        ask.header("authorization"),
        Some(format!("Bearer {}", resend_key()))
    );
    assert_eq!(home.subscription("grok").await["way"], json!("grok_email"));
}

#[tokio::test]
async fn grok_cannot_be_woken_through_claudes_scheduled_task() {
    let home = SeatsHome::set_up().await;

    let reply = home
        .tim_sets_up_subscription("grok", a_claude_wake_link())
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_agent_cannot_set_up_a_subscription_with_its_own_key() {
    let home = SeatsHome::set_up().await;

    let reply = Visit::new(&home.board.app)
        .with_key(&home.board.claude_key)
        .send(
            "PUT",
            "/api/agent-seats/claude/subscription",
            Some(a_claude_wake_link()),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn removing_the_plan_forgets_the_wake_link() {
    let home = SeatsHome::with_claude_plan().await;

    let reply = home
        .board
        .tim_sends("DELETE", "/api/agent-seats/claude/subscription", None)
        .await;

    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(home.subscription("claude").await, serde_json::Value::Null);
}
