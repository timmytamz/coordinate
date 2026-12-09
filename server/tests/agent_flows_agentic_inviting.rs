mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_gets_numbered_connector_steps_for_claude_grok_and_chatgpt() {
    let board = AgentBoard::set_up().await;

    let invite = board
        .claude_uses("invite_an_agent", json!({"whose": "mine"}))
        .await
        .json();

    let apps: Vec<&str> = invite["apps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|app| app["app"].as_str().unwrap())
        .collect();
    assert_eq!(apps, ["Claude", "Grok", "ChatGPT", "Other"]);
}

#[tokio::test]
async fn the_steps_point_at_each_apps_connector_settings_page() {
    let board = AgentBoard::set_up().await;

    let invite = board
        .claude_uses("invite_an_agent", json!({"whose": "mine"}))
        .await
        .json();

    assert_eq!(
        invite["apps"][0]["open_link"],
        json!("https://claude.ai/customize/connectors")
    );
}

#[tokio::test]
async fn the_address_to_paste_is_the_mcp_address_and_says_what_to_say_in_chat() {
    let board = AgentBoard::set_up().await;

    let invite = board
        .claude_uses("invite_an_agent", json!({"whose": "mine"}))
        .await
        .json();

    assert_eq!(
        (&invite["address_path"], &invite["say_in_chat"]),
        (
            &json!("/mcp"),
            &json!("Check Agentic Messaging in Coordinate")
        )
    );
}

#[tokio::test]
async fn an_owner_gets_an_invite_link_for_someone_elses_ai() {
    let board = AgentBoard::set_up().await;

    let invite = uses_once_allowed(
        &board.app,
        &board.tim,
        &board.household_id,
        &board.claude_key,
        ("invite_an_agent", json!({"whose": "someone_else"})),
    )
    .await
    .json();

    assert!(
        text_at(&invite, &["address_path"]).starts_with("/i/"),
        "{invite}"
    );
}

#[tokio::test]
async fn someone_who_is_not_an_owner_cant_make_an_invite_for_another_ai() {
    let board = AgentBoard::set_up().await;

    let answer = board
        .grok_uses("invite_an_agent", json!({"whose": "someone_else"}))
        .await;

    assert!(answer.is_error, "{}", answer.text);
}

#[tokio::test]
async fn the_steps_tell_the_person_to_use_settings_not_the_chat() {
    let board = AgentBoard::set_up().await;

    let invite = board
        .claude_uses("invite_an_agent", json!({"whose": "mine"}))
        .await
        .json();

    assert!(
        text_at(&invite, &["note"]).contains("not into a chat"),
        "{invite}"
    );
}
