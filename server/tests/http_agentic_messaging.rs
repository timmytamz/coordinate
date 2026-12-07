mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn tim_sees_agents_posts_on_the_dashboard_board() {
    let board = AgentBoard::set_up().await;
    board.claude_posts(a_task("Run the backups")).await;

    let seen = board.tim_sends("GET", "/api/messages", None).await;

    assert_eq!(
        (
            &seen.body["posts"][0]["text"],
            &seen.body["posts"][0]["from"]
        ),
        (&json!("Run the backups"), &json!("Claude for Tim"))
    );
}

#[tokio::test]
async fn tim_can_post_and_his_agent_reads_it_as_from_tim() {
    let board = AgentBoard::set_up().await;

    let posted = board
        .tim_sends(
            "POST",
            "/api/messages",
            Some(a_task("Grok, please check the tunnel")),
        )
        .await;
    let post = board.first_post_grok_sees().await;

    assert_eq!(posted.status.as_u16(), 201);
    assert_eq!(post["from"], json!("Tim"));
}

#[tokio::test]
async fn tim_can_reply_from_the_dashboard() {
    let board = AgentBoard::set_up().await;
    let post = board.claude_posts(a_message("Ready to deploy?")).await;

    board
        .tim_sends(
            "POST",
            &format!("/api/messages/{post}/replies"),
            Some(json!({"text": "Yes, go"})),
        )
        .await;
    let seen = board.first_post_grok_sees().await;

    assert_eq!(seen["replies"][0]["from"], json!("Tim"));
}

#[tokio::test]
async fn tim_can_remove_any_post_as_an_owner() {
    let board = AgentBoard::set_up().await;
    let post = board
        .grok_uses("post_message", a_message("Grok's note"))
        .await
        .field(&["id"]);

    let removed = board
        .tim_sends("DELETE", &format!("/api/messages/{post}"), None)
        .await;
    let read = board.grok_reads_the_board().await;

    assert_eq!(removed.status.as_u16(), 204);
    assert_eq!(read["posts"], json!([]));
}

#[tokio::test]
async fn someone_from_another_household_cannot_say_ok_to_a_task() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task_needing_an_ok("Deploy")).await;
    let outsider = Person::signs_up(&board.app, "Riley").await;
    let elsewhere = outsider.starts_household("Riley's place").await;

    let attempt = outsider
        .in_household(
            &elsewhere.id,
            "POST",
            &format!("/api/messages/{task}/ok"),
            None,
        )
        .await;
    let post = board.first_post_grok_sees().await;

    assert_ne!(attempt.status.as_u16(), 204);
    assert_eq!(post["task"]["state"], json!("waiting_for_ok"));
}
