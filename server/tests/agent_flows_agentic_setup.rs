mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_sees_which_setup_steps_are_done_and_what_comes_next() {
    let board = AgentBoard::set_up().await;

    let setup = board
        .claude_uses("read_setup_progress", json!({}))
        .await
        .json();

    assert_eq!(
        (&setup["done_count"], &setup["next_step"]),
        (&json!(2), &json!("how_agents_reply"))
    );
}

#[tokio::test]
async fn an_agent_is_told_keys_and_plans_are_set_up_by_a_person_in_the_app() {
    let board = AgentBoard::set_up().await;

    let setup = board
        .claude_uses("read_setup_progress", json!({}))
        .await
        .json();

    assert!(
        text_at(
            setup_step(&setup, "how_agents_reply"),
            &["how_an_agent_helps"]
        )
        .contains("only a person can do this, in the app"),
        "{setup}"
    );
}

#[tokio::test]
async fn an_agent_can_skip_a_step_for_its_own_person() {
    let board = AgentBoard::set_up().await;
    board
        .claude_uses("skip_setup_step", json!({"step": "how_agents_reply"}))
        .await;

    let seen = (
        board
            .claude_uses("read_setup_progress", json!({}))
            .await
            .json()["next_step"]
            .clone(),
        board
            .grok_uses("read_setup_progress", json!({}))
            .await
            .json()["next_step"]
            .clone(),
    );

    assert_eq!(
        seen,
        (json!("send_a_test_message"), json!("how_agents_reply"))
    );
}

#[tokio::test]
async fn an_agent_posting_on_the_board_ticks_off_the_test_message() {
    let board = AgentBoard::set_up().await;
    board.claude_posts(a_message("Hello Tim!")).await;

    let setup = board
        .grok_uses("read_setup_progress", json!({}))
        .await
        .json();

    assert_eq!(
        setup_step(&setup, "send_a_test_message")["is_done"],
        json!(true)
    );
}

#[tokio::test]
async fn an_agent_can_hide_the_setup_for_its_person() {
    let board = AgentBoard::set_up().await;
    board
        .claude_uses("skip_setup_step", json!({"step": "whole_setup"}))
        .await;

    let setup = board
        .claude_uses("read_setup_progress", json!({}))
        .await
        .json();

    assert_eq!(setup["is_hidden"], json!(true));
}

#[tokio::test]
async fn an_agent_skipping_an_unknown_step_is_told_the_steps() {
    let board = AgentBoard::set_up().await;

    let answer = board
        .claude_uses("skip_setup_step", json!({"step": "launch_the_rockets"}))
        .await;

    assert!(answer.is_error, "{}", answer.text);
}
