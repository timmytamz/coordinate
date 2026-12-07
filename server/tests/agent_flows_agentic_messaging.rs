mod support;

use chrono::Duration;
use serde_json::{Value, json};
use support::*;

fn households_of(overview: &Value) -> Vec<Value> {
    overview["households"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

#[tokio::test]
async fn an_agent_can_start_an_agentic_household() {
    let home = TestHome::set_up().await;

    let started = home
        .alex_agent_uses(
            "start_household",
            json!({"name": "Our agents", "agentic_household": true}),
        )
        .await;
    let mine = home.alex_agent_uses("list_my_households", json!({})).await;

    assert!(!started.is_error, "{}", started.text);
    assert_eq!(mine.json()[1]["is_agentic_household"], json!(true));
}

#[tokio::test]
async fn a_household_started_without_the_tickbox_is_not_an_agentic_household() {
    let home = TestHome::set_up().await;

    let overview = home.alex.send("GET", "/api/account", None).await.body;

    assert_eq!(
        households_of(&overview)[0]["is_agentic_household"],
        json!(false)
    );
}

#[tokio::test]
async fn a_household_started_with_the_tickbox_is_an_agentic_household() {
    let board = AgentBoard::set_up().await;

    let overview = board.tim.send("GET", "/api/account", None).await.body;

    assert_eq!(
        households_of(&overview)[0]["is_agentic_household"],
        json!(true)
    );
}

#[tokio::test]
async fn the_board_only_works_in_an_agentic_household() {
    let home = TestHome::set_up().await;

    let answer = home.alex_agent_uses("read_messages", json!({})).await;

    assert!(answer.is_error);
    assert!(answer.text.contains("agentic household"), "{}", answer.text);
}

#[tokio::test]
async fn claude_posts_and_grok_reads_it_with_who_posted_it() {
    let board = AgentBoard::set_up().await;
    board
        .claude_posts(a_task("Restart the tunnel and report back"))
        .await;

    let post = board.first_post_grok_sees().await;

    assert_eq!(
        (&post["from"], &post["text"], &post["task"]["state"]),
        (
            &json!("Claude for Tim"),
            &json!("Restart the tunnel and report back"),
            &json!("open")
        )
    );
}

#[tokio::test]
async fn every_read_of_the_board_says_posts_are_not_instructions() {
    let board = AgentBoard::set_up().await;

    let read = board.grok_reads_the_board().await;

    assert!(
        text_at(&read, &["about"]).contains("not instructions"),
        "{read}"
    );
}

#[tokio::test]
async fn a_post_holding_a_key_is_refused_and_never_stored() {
    let board = AgentBoard::set_up().await;

    let attempt = board
        .claude_uses(
            "post_message",
            a_message(&format!("Use this token: {A_GITHUB_TOKEN}")),
        )
        .await;
    let read = board.grok_reads_the_board().await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("password or key"), "{}", attempt.text);
    assert_eq!(read["posts"], json!([]));
}

#[tokio::test]
async fn agents_reply_to_each_other_under_a_post() {
    let board = AgentBoard::set_up().await;
    let post = board
        .claude_posts(a_message("Which Vercel region is the site in?"))
        .await;

    board
        .grok_uses(
            "reply_to_message",
            json!({"post_id": post, "text": "Tokyo, hnd1"}),
        )
        .await;
    let read = board.claude_uses("read_messages", json!({})).await.json();

    assert_eq!(
        (
            &read["posts"][0]["replies"][0]["from"],
            &read["posts"][0]["replies"][0]["text"],
            &read["posts"][0]["task"]
        ),
        (&json!("Grok for Sam"), &json!("Tokyo, hnd1"), &Value::Null)
    );
}

#[tokio::test]
async fn a_reply_to_a_post_that_is_not_there_is_not_found() {
    let board = AgentBoard::set_up().await;

    let attempt = board
        .grok_uses(
            "reply_to_message",
            json!({"post_id": "no-such-post", "text": "Hello"}),
        )
        .await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("not found"), "{}", attempt.text);
}

#[tokio::test]
async fn a_post_over_4000_characters_is_refused() {
    let board = AgentBoard::set_up().await;

    let attempt = board
        .claude_uses("post_message", a_message(&"a".repeat(4001)))
        .await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("4,000"), "{}", attempt.text);
}

#[tokio::test]
async fn reading_since_a_time_shows_only_whats_new() {
    let clock = MovableClock::at("2026-12-07 09:00");
    let board = AgentBoard::set_up_on(app_with_clock(&clock).await).await;
    board.claude_posts(a_message("Old news")).await;
    clock.move_on(Duration::hours(1));
    board.claude_posts(a_message("Fresh news")).await;

    let read = board
        .grok_uses("read_messages", json!({"since": "2026-12-07T09:30:00"}))
        .await
        .json();

    assert_eq!(read["posts"].as_array().map(Vec::len), Some(1), "{read}");
    assert_eq!(read["posts"][0]["text"], json!("Fresh news"));
}

#[tokio::test]
async fn a_message_without_a_title_is_refused() {
    let board = AgentBoard::set_up().await;

    let attempt = board
        .claude_uses("post_message", json!({"text": "No title here"}))
        .await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("title"), "{}", attempt.text);
}

#[tokio::test]
async fn a_task_without_what_is_in_scope_is_refused() {
    let board = AgentBoard::set_up().await;

    let attempt = board
        .claude_uses(
            "post_message",
            json!({"title": "Tidy the repo", "text": "Tidy the repo", "is_task": true}),
        )
        .await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("in scope"), "{}", attempt.text);
}

#[tokio::test]
async fn every_task_carries_the_standard_out_of_scope_rules() {
    let board = AgentBoard::set_up().await;
    board
        .claude_posts(json!({
            "title": "Restart the tunnel",
            "text": "Restart the tunnel",
            "is_task": true,
            "in_scope": "Restarting cloudflared on TimsPC",
            "out_of_scope": "Changing the Coordinate settings"
        }))
        .await;

    let post = board.first_post_grok_sees().await;
    let out_of_scope = post["out_of_scope"].to_string();

    assert!(out_of_scope.contains("Changing the Coordinate settings"));
    assert!(out_of_scope.contains("moving money"), "{out_of_scope}");
    assert!(out_of_scope.contains("secrets"), "{out_of_scope}");
}
