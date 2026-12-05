mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_add_on_answers_its_own_web_address() {
    let home = AddOnHome::set_up().await;

    let reply = home.alex_sees("GET", ADD_ON_ADDRESS, None).await;

    assert_eq!(
        (reply.status, reply.text.as_str()),
        (StatusCode::OK, "hello from the add-on")
    );
}

#[tokio::test]
async fn an_agent_is_offered_the_add_on_tools_and_can_use_them() {
    let home = AddOnHome::set_up().await;

    let offered = home.offered_tool_names().await;
    let answer = home.home.alex_agent_uses(ADD_ON_TOOL, json!({})).await;

    assert!(offered.contains(&ADD_ON_TOOL.to_string()), "{offered:?}");
    assert_eq!(
        (answer.is_error, answer.text.as_str()),
        (false, "the add-on answered")
    );
}

#[tokio::test]
async fn a_free_copy_offers_no_add_on_tools() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/mcp", Some(call(ADD_ON_TOOL, json!({}))))
        .await;

    assert_eq!(reply.body["error"]["code"], json!(-32602), "{}", reply.text);
}

#[tokio::test]
async fn an_add_on_is_asked_before_the_dashboard_changes_anything() {
    let home = AddOnHome::set_up().await;

    home.alex_sees("GET", "/api/chores", None).await;
    home.alex_sees(
        "POST",
        "/api/chores",
        Some(json!({"title": "Water the plants"})),
    )
    .await;

    assert_eq!(
        home.add_on.changes_asked_about().last().map(String::as_str),
        Some("POST /api/chores")
    );
}

#[tokio::test]
async fn an_add_on_can_pause_changes_from_the_dashboard() {
    let home = AddOnHome::set_up().await;
    home.add_on.pause_changes();

    let reply = home
        .alex_sees(
            "POST",
            "/api/chores",
            Some(json!({"title": "Water the plants"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.text);
    assert_eq!(reply.body["error"], json!(PAUSED_MESSAGE));
}

#[tokio::test]
async fn an_add_on_can_pause_changes_from_agents() {
    let home = AddOnHome::set_up().await;
    home.add_on.pause_changes();

    let answer = home
        .home
        .alex_agent_uses("add_chore", json!({"title": "Water the plants"}))
        .await;

    assert!(answer.is_error, "{}", answer.text);
    assert!(answer.text.contains(PAUSED_MESSAGE), "{}", answer.text);
    assert_eq!(
        home.add_on.changes_asked_about().last().map(String::as_str),
        Some("tool add_chore")
    );
}

#[tokio::test]
async fn an_add_on_hears_when_a_household_starts() {
    let home = AddOnHome::set_up().await;

    let started = home.add_on.started_households();

    assert_eq!(started, vec![home.home.household_id.clone()]);
}

#[tokio::test]
async fn an_add_on_can_keep_a_household_from_being_deleted() {
    let home = AddOnHome::set_up().await;
    home.add_on.keep_households();

    let reply = home
        .alex_sees(
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.text);
    assert_eq!(reply.body["error"], json!(KEPT_MESSAGE));
}
