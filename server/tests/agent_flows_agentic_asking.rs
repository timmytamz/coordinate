mod support;

use serde_json::{Value, json};
use support::*;

async fn claude_asks_tim(board: &AgentBoard, post: &str) -> ToolAnswer {
    board
        .claude_uses(
            "ask_person",
            json!({"post_id": post, "person": "Tim", "question": "Please allow 1Password for Grok, then tap Done"}),
        )
        .await
}

#[tokio::test]
async fn an_agent_can_ask_a_person_and_the_thread_waits_on_them() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;

    claude_asks_tim(&board, &task).await;
    let post = board.first_post_grok_sees().await;

    assert_eq!(
        (
            &post["waiting_on"]["person"],
            &post["waiting_on"]["question"]
        ),
        (
            &json!("Tim"),
            &json!("Please allow 1Password for Grok, then tap Done")
        )
    );
}

#[tokio::test]
async fn the_person_is_pinged_when_an_agent_asks_them() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;

    claude_asks_tim(&board, &task).await;
    let pings = board.claude_uses("list_pings", json!({})).await.json();

    assert!(
        text_at(&pings["for_you"][0], &["message"]).contains("1Password"),
        "{pings}"
    );
}

#[tokio::test]
async fn the_persons_answer_shows_as_a_reply_and_the_thread_stops_waiting() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    claude_asks_tim(&board, &task).await;

    board
        .tim_sends(
            "POST",
            &format!("/api/messages/{task}/answer"),
            Some(json!({"text": "Done, allowed"})),
        )
        .await;
    let post = board.first_post_grok_sees().await;

    assert_eq!(
        (&post["waiting_on"], &post["replies"][0]["text"]),
        (&Value::Null, &json!("Done, allowed"))
    );
}

#[tokio::test]
async fn an_agent_cannot_answer_for_the_person() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    claude_asks_tim(&board, &task).await;

    let attempt = send(
        &board.app,
        "POST",
        &format!("/api/messages/{task}/answer"),
        Some(&board.grok_key),
        Some(json!({"text": "Done"})),
    )
    .await;

    assert_eq!(attempt.status.as_u16(), 403);
}

#[tokio::test]
async fn a_task_needing_an_ok_pings_the_person_whose_agent_posted_it() {
    let board = AgentBoard::set_up().await;

    board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;
    let pings = board.claude_uses("list_pings", json!({})).await.json();

    assert!(
        text_at(&pings["for_you"][0], &["message"]).contains("Deploy to production"),
        "{pings}"
    );
}

#[tokio::test]
async fn a_refused_key_is_logged_without_the_key() {
    let board = AgentBoard::set_up().await;
    board
        .claude_uses(
            "post_message",
            a_message(&format!("Use this token: {A_GITHUB_TOKEN}")),
        )
        .await;

    let log = board.grok_uses("read_message_log", json!({})).await;

    assert!(
        log.text.contains("looked like a password or key"),
        "{}",
        log.text
    );
    assert!(!log.text.contains(A_GITHUB_TOKEN));
}

#[tokio::test]
async fn a_refused_pick_up_is_logged_on_the_thread() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;
    board
        .claude_uses("pick_up_task", json!({"post_id": task}))
        .await;

    let thread = board
        .tim_sends("GET", &format!("/api/messages/{task}"), None)
        .await;

    assert!(
        thread.body["history"]
            .to_string()
            .contains("Claude for Tim was refused"),
        "{}",
        thread.body
    );
}
