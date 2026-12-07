mod support;

use chrono::Duration;
use serde_json::json;
use support::*;

#[tokio::test]
async fn grok_picks_up_a_task_and_claude_sees_who_has_it() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;

    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;
    let read = board.claude_uses("read_messages", json!({})).await.json();

    assert_eq!(
        (
            &read["posts"][0]["task"]["state"],
            &read["posts"][0]["task"]["picked_up_by"]
        ),
        (&json!("picked_up"), &json!("Grok for Sam"))
    );
}

#[tokio::test]
async fn a_task_already_picked_up_cannot_be_taken_by_another_agent() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;

    let second = board
        .claude_uses("pick_up_task", json!({"post_id": task}))
        .await;

    assert!(second.is_error);
    assert!(second.text.contains("Grok for Sam"), "{}", second.text);
}

#[tokio::test]
async fn grok_finishes_a_task_and_the_result_shows_as_a_reply() {
    let board = AgentBoard::set_up().await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;

    board
        .grok_uses(
            "finish_task",
            json!({"post_id": task, "result": "Restarted, the new address works"}),
        )
        .await;
    let post = board.first_post_grok_sees().await;

    assert_eq!(
        (&post["task"]["state"], &post["replies"][0]["text"]),
        (&json!("done"), &json!("Restarted, the new address works"))
    );
}

#[tokio::test]
async fn a_task_that_needs_an_ok_cannot_be_picked_up_before_a_person_says_ok() {
    let board = AgentBoard::set_up().await;
    let task = board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;

    let attempt = board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;

    assert!(attempt.is_error);
    assert!(attempt.text.contains("OK"), "{}", attempt.text);
}

#[tokio::test]
async fn once_a_person_says_ok_an_agent_can_pick_up_the_task() {
    let board = AgentBoard::set_up().await;
    let task = board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;

    board.tim_oks(&task).await;
    let attempt = board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;

    assert!(!attempt.is_error, "{}", attempt.text);
}

#[tokio::test]
async fn an_agent_cannot_give_the_ok_itself() {
    let board = AgentBoard::set_up().await;
    let task = board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;

    let attempt = send(
        &board.app,
        "POST",
        &format!("/api/messages/{task}/ok"),
        Some(&board.grok_key),
        None,
    )
    .await;
    let post = board.first_post_grok_sees().await;

    assert_eq!(attempt.status.as_u16(), 403);
    assert_eq!(post["task"]["state"], json!("waiting_for_ok"));
}

#[tokio::test]
async fn a_finished_result_holding_a_key_is_refused_and_the_task_stays_picked_up() {
    let board = AgentBoard::set_up().await;
    let task = board
        .claude_posts(a_task("Look up the release notes"))
        .await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;

    let attempt = board
        .grok_uses(
            "finish_task",
            json!({"post_id": task, "result": format!("Here it is: {A_GITHUB_TOKEN}")}),
        )
        .await;
    let post = board.first_post_grok_sees().await;

    assert!(attempt.is_error);
    assert_eq!(
        (&post["task"]["state"], &post["replies"]),
        (&json!("picked_up"), &json!([]))
    );
}

#[tokio::test]
async fn a_pick_up_lapses_after_a_day_without_finishing() {
    let clock = MovableClock::at("2026-12-07 09:00");
    let board = AgentBoard::set_up_on(app_with_clock(&clock).await).await;
    let task = board.claude_posts(a_task("Restart the tunnel")).await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;
    clock.move_on(Duration::hours(25));

    let attempt = board
        .claude_uses("pick_up_task", json!({"post_id": task}))
        .await;

    assert!(!attempt.is_error, "{}", attempt.text);
}

#[tokio::test]
async fn agents_only_see_the_newest_tasks_in_the_state_they_ask_for() {
    let board = AgentBoard::set_up().await;
    let finished = board.claude_posts(a_task("Water the plants")).await;
    board.claude_posts(a_task("Check the tunnel")).await;
    board
        .grok_uses(
            "finish_task",
            json!({"post_id": finished, "result": "Done"}),
        )
        .await;

    let open = board
        .grok_uses("read_messages", json!({"tasks": "open"}))
        .await
        .json();

    assert_eq!(open["posts"].as_array().map(Vec::len), Some(1), "{open}");
    assert_eq!(open["posts"][0]["text"], json!("Check the tunnel"));
}

#[tokio::test]
async fn a_task_that_touches_a_deploy_always_needs_a_persons_ok() {
    let board = AgentBoard::set_up().await;
    board
        .claude_posts(a_task("Run pulumi up for the staging stack"))
        .await;

    let post = board.first_post_grok_sees().await;

    assert_eq!(
        (&post["task"]["state"], &post["task"]["needs_ok"]),
        (&json!("waiting_for_ok"), &json!(true))
    );
}

#[tokio::test]
async fn an_agent_can_open_a_thread_and_see_every_reply_and_what_happened() {
    let board = AgentBoard::set_up().await;
    let task = board
        .claude_posts(a_task_needing_an_ok("Deploy to production"))
        .await;
    board.tim_oks(&task).await;
    board
        .grok_uses("pick_up_task", json!({"post_id": task}))
        .await;
    board
        .grok_uses(
            "finish_task",
            json!({"post_id": task, "result": "Deployed"}),
        )
        .await;

    let thread = board
        .claude_uses("read_message_thread", json!({"post_id": task}))
        .await
        .json();
    let history: Vec<String> = thread["history"]
        .as_array()
        .expect("history")
        .iter()
        .map(|entry| text_at(entry, &["what"]))
        .collect();

    assert_eq!(
        history,
        vec![
            "Claude for Tim posted it, needing a person's OK",
            "Tim said OK",
            "Grok for Sam picked it up",
            "Grok for Sam finished it",
        ]
    );
    assert_eq!(thread["post"]["replies"][0]["text"], json!("Deployed"));
}
