mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn tim_can_add_claude_with_his_anthropic_key_and_never_sees_the_key_again() {
    let home = SeatsHome::set_up().await;

    let added = home.tim_adds_seat("claude", a_claude_seat()).await;
    let seats = home.seats().await;

    assert_eq!(added.status, StatusCode::OK, "{}", added.body);
    assert_eq!(
        home.ai.last_ask().header("x-api-key"),
        Some(TIMS_ANTHROPIC_KEY.to_string())
    );
    assert!(!seats.to_string().contains(TIMS_ANTHROPIC_KEY));
    assert_eq!(seats["seats"][0]["key_owner"], json!("Tim"));
}

#[tokio::test]
async fn a_new_seat_starts_with_a_one_dollar_daily_limit_and_nothing_spent() {
    let home = SeatsHome::with_claude_seat().await;

    let claude = home.seat("claude").await;

    assert_eq!(
        (
            claude["daily_limit_us_dollars"].clone(),
            claude["spent_today_us_dollars"].clone()
        ),
        (json!(1.0), json!(0.0))
    );
}

#[tokio::test]
async fn claude_uses_sonnet_unless_tim_picks_another_model() {
    let home = SeatsHome::with_claude_seat().await;

    assert_eq!(
        home.seat("claude").await["model"],
        json!("claude-sonnet-5-5")
    );
}

#[tokio::test]
async fn the_model_choices_show_their_prices() {
    let home = SeatsHome::set_up().await;

    let choices = home.seats().await["model_choices"]["claude"].clone();

    assert_eq!(
        (
            choices[0]["model"].clone(),
            choices[0]["us_dollars_per_million_read"].clone()
        ),
        (json!("claude-haiku-5-5"), json!(0.1))
    );
}

#[tokio::test]
async fn tim_can_change_the_model_and_the_daily_limit() {
    let home = SeatsHome::with_claude_seat().await;

    home.tim_changes_seat(
        "claude",
        json!({"model": "claude-haiku-5-5", "daily_limit_us_dollars": 2.5}),
    )
    .await;
    let claude = home.seat("claude").await;

    assert_eq!(
        (
            claude["model"].clone(),
            claude["daily_limit_us_dollars"].clone()
        ),
        (json!("claude-haiku-5-5"), json!(2.5))
    );
}

#[tokio::test]
async fn a_daily_limit_must_be_more_than_nothing_and_at_most_fifty_dollars() {
    let home = SeatsHome::with_claude_seat().await;

    let too_much = home
        .tim_changes_seat("claude", json!({"daily_limit_us_dollars": 500}))
        .await;
    let nothing = home
        .tim_changes_seat("claude", json!({"daily_limit_us_dollars": 0}))
        .await;

    assert_eq!(
        (too_much.status, nothing.status),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            StatusCode::UNPROCESSABLE_ENTITY
        )
    );
}

#[tokio::test]
async fn grok_can_be_paid_for_with_an_openrouter_key() {
    let home = SeatsHome::set_up().await;

    home.tim_adds_seat(
        "grok",
        json!({"pays_with": "openrouter", "key": TIMS_OPENROUTER_KEY}),
    )
    .await;

    assert_eq!(
        (
            home.ai.last_ask().address,
            home.seat("grok").await["model"].clone()
        ),
        (
            "https://openrouter.ai/api/v1/chat/completions".to_string(),
            json!("x-ai/grok-4.3")
        )
    );
}

#[tokio::test]
async fn tim_can_reuse_the_openrouter_link_he_made_for_talk() {
    let home = SeatsHome::set_up().await;
    home.ai.will_say("Hello");
    home.board
        .tim_sends(
            "PUT",
            "/api/talk/ai",
            Some(json!({"provider": "openrouter", "key": TIMS_OPENROUTER_KEY})),
        )
        .await;

    let added = home
        .tim_adds_seat("claude", json!({"pays_with": "talk_openrouter"}))
        .await;

    assert_eq!(added.status, StatusCode::OK, "{}", added.body);
    assert_eq!(
        home.ai.last_ask().header("authorization"),
        Some(format!("Bearer {TIMS_OPENROUTER_KEY}"))
    );
}

#[tokio::test]
async fn claude_cannot_be_paid_for_with_an_xai_key() {
    let home = SeatsHome::set_up().await;

    let added = home
        .tim_adds_seat("claude", json!({"pays_with": "xai", "key": TIMS_XAI_KEY}))
        .await;

    assert_eq!(added.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_key_the_ai_company_refuses_is_not_saved() {
    let home = SeatsHome::set_up().await;
    home.ai.will_answer(401, json!({"error": "invalid key"}));

    let added = home
        .board
        .tim_sends("PUT", "/api/agent-seats/claude", Some(a_claude_seat()))
        .await;

    assert_eq!(
        (added.status, home.seat("claude").await),
        (StatusCode::UNPROCESSABLE_ENTITY, serde_json::Value::Null)
    );
}

#[tokio::test]
async fn seats_only_work_in_an_agentic_household() {
    let home = TestHome::set_up().await;

    let added = home
        .alex
        .in_household(
            &home.household_id,
            "PUT",
            "/api/agent-seats/claude",
            Some(a_claude_seat()),
        )
        .await;

    assert_eq!(added.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn only_the_person_who_added_a_seat_or_an_owner_can_change_it() {
    let home = SeatsHome::with_claude_seat().await;

    let sams_change = home
        .board
        .sam
        .in_household(
            &home.board.household_id,
            "PATCH",
            "/api/agent-seats/claude",
            Some(json!({"daily_limit_us_dollars": 40})),
        )
        .await;

    assert_eq!(sams_change.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn anyone_in_the_home_can_pause_a_seat() {
    let home = SeatsHome::with_claude_seat().await;

    home.board
        .sam
        .in_household(
            &home.board.household_id,
            "PATCH",
            "/api/agent-seats/claude",
            Some(json!({"is_paused": true})),
        )
        .await;

    assert_eq!(home.seat("claude").await["is_paused"], json!(true));
}

#[tokio::test]
async fn removing_a_seat_forgets_its_key() {
    let home = SeatsHome::with_claude_seat().await;

    home.board
        .tim_sends("DELETE", "/api/agent-seats/claude", None)
        .await;

    assert_eq!(home.seat("claude").await, serde_json::Value::Null);
}
