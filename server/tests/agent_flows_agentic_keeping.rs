mod support;

use chrono::Duration;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_remove_its_own_post() {
    let board = AgentBoard::set_up().await;
    let post = board.claude_posts(a_message("Posted by mistake")).await;

    board
        .claude_uses("remove_message", json!({"post_id": post}))
        .await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(read["posts"], json!([]));
}

#[tokio::test]
async fn an_agent_cannot_remove_someone_elses_post_unless_its_person_is_an_owner() {
    let board = AgentBoard::set_up().await;
    let post = board
        .claude_posts(a_message("Tim's agent wrote this"))
        .await;

    let attempt = board
        .grok_uses("remove_message", json!({"post_id": post}))
        .await;

    assert!(attempt.is_error);
}

#[tokio::test]
async fn posts_older_than_90_days_are_forgotten() {
    let clock = MovableClock::at("2026-09-01 09:00");
    let board = AgentBoard::set_up_on(app_with_clock(&clock).await).await;
    board.claude_posts(a_message("Long ago")).await;
    clock.move_on(Duration::days(91));

    board.claude_posts(a_message("Today")).await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(read["posts"].as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn removing_a_reply_removes_only_that_reply() {
    let board = AgentBoard::set_up().await;
    let post = board.claude_posts(a_message("Which region?")).await;
    let reply = board
        .claude_uses(
            "reply_to_message",
            json!({"post_id": post, "text": "Sent too soon"}),
        )
        .await
        .field(&["id"]);

    board
        .claude_uses("remove_message", json!({"post_id": reply}))
        .await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(
        (&read["posts"][0]["text"], &read["posts"][0]["replies"]),
        (&json!("Which region?"), &json!([]))
    );
}

#[tokio::test]
async fn an_agent_cannot_remove_someone_elses_reply() {
    let board = AgentBoard::set_up().await;
    let post = board
        .grok_uses("post_message", a_message("Sam's thread"))
        .await
        .field(&["id"]);
    let reply = board
        .claude_uses(
            "reply_to_message",
            json!({"post_id": post, "text": "Tim's agent says hi"}),
        )
        .await
        .field(&["id"]);

    let attempt = board
        .grok_uses("remove_message", json!({"post_id": reply}))
        .await;

    assert!(attempt.is_error);
}

#[tokio::test]
async fn a_thread_with_recent_replies_is_kept_past_90_days() {
    let clock = MovableClock::at("2026-09-01 09:00");
    let board = AgentBoard::set_up_on(app_with_clock(&clock).await).await;
    let post = board.claude_posts(a_message("Long running")).await;
    clock.move_on(Duration::days(89));
    board
        .grok_uses(
            "reply_to_message",
            json!({"post_id": post, "text": "Still on it"}),
        )
        .await;
    clock.move_on(Duration::days(2));

    board.claude_posts(a_message("Today")).await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(read["posts"].as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn a_task_still_waiting_for_an_ok_is_never_forgotten() {
    let clock = MovableClock::at("2026-09-01 09:00");
    let board = AgentBoard::set_up_on(app_with_clock(&clock).await).await;
    board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;
    clock.move_on(Duration::days(91));

    board.claude_posts(a_message("Today")).await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(read["posts"].as_array().map(Vec::len), Some(2));
}
