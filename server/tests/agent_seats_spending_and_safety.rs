mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn each_reply_shows_what_it_cost() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai
        .will_answer(200, claude_says_using("Lemon chicken.", 10_000, 1_000));

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(
        home.replies(&post_id).await[0]["run_cost_us_dollars"],
        json!(0.03)
    );
    assert_eq!(
        home.seat("claude").await["spent_today_us_dollars"],
        json!(0.03)
    );
}

#[tokio::test]
async fn claude_stops_for_the_day_at_its_spending_limit() {
    let home = SeatsHome::with_claude_seat().await;
    home.tim_changes_seat("claude", json!({"daily_limit_us_dollars": 0.05}))
        .await;
    home.ai
        .will_answer(200, claude_says_using("Expensive answer", 20_000, 2_000));
    let first = home.tim_posts("One", "@Claude first").await;
    let asks_before = home.ai.times_asked();

    let second = home.tim_posts("Two", "@Claude second").await;

    assert_eq!(home.reply_texts(&first).await, vec!["Expensive answer"]);
    assert_eq!(
        (home.ai.times_asked(), home.replies(&second).await.len()),
        (asks_before, 0)
    );
    assert!(
        home.log_lines(&second)
            .await
            .iter()
            .any(|line| line.contains("daily limit"))
    );
}

#[tokio::test]
async fn the_limit_starts_again_the_next_day() {
    let home = SeatsHome::with_claude_seat().await;
    home.tim_changes_seat("claude", json!({"daily_limit_us_dollars": 0.05}))
        .await;
    home.ai
        .will_answer(200, claude_says_using("Expensive answer", 20_000, 2_000));
    home.tim_posts("One", "@Claude first").await;
    home.clock.move_on(chrono::Duration::days(1));
    home.ai.will_say("Fresh day");

    let next_day = home.tim_posts("Two", "@Claude second").await;

    assert_eq!(home.reply_texts(&next_day).await, vec!["Fresh day"]);
}

#[tokio::test]
async fn a_key_that_stopped_working_is_shown_and_nothing_is_posted() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_answer(401, json!({"error": "revoked"}));

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(home.replies(&post_id).await.len(), 0);
    assert_eq!(
        home.seat("claude").await["key_stopped_working"],
        json!(true)
    );
}

#[tokio::test]
async fn a_reply_that_looks_like_a_key_is_refused_and_logged() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_say(&format!("Here it is: {A_GITHUB_TOKEN}"));

    let post_id = home.tim_posts("Token", "@Claude what's the token?").await;

    assert_eq!(home.replies(&post_id).await.len(), 0);
    assert!(
        home.log_lines(&post_id)
            .await
            .iter()
            .any(|line| line.contains("refused"))
    );
}

#[tokio::test]
async fn a_change_that_needs_a_tap_is_not_done_by_a_seat() {
    let home = SeatsHome::with_claude_seat().await;
    home.board
        .tim_sends("POST", "/api/items", Some(milk()))
        .await;
    home.ai
        .will_use_tool("remove_item", json!({"name": "Milk"}));
    home.ai.will_say("That needs Tim.");

    home.tim_posts("Milk", "@Claude throw out the milk").await;
    let fridge = home.board.tim_sends("GET", "/api/items", None).await.body;

    assert_eq!(fridge.as_array().map(Vec::len), Some(1));
}
