mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn deleting_shared_feedback_also_removes_the_teams_copy() {
    let sharing = SharingHome::set_up().await;
    let sent = sharing.alex_shares("Dark mode").await;

    sharing
        .home
        .as_alex(
            "DELETE",
            &format!("/api/feedback/{}", sent.body["id"].as_str().unwrap()),
            None,
        )
        .await;

    assert_eq!(sharing.team.messages_tim_sees().await, Vec::<String>::new());
}

#[tokio::test]
async fn shared_feedback_is_kept_when_the_teams_copy_cannot_be_removed_yet() {
    let sharing = SharingHome::set_up().await;
    let sent = sharing.alex_shares("Dark mode").await;
    sharing.team_goes_offline();

    let reply = sharing
        .home
        .as_alex(
            "DELETE",
            &format!("/api/feedback/{}", sent.body["id"].as_str().unwrap()),
            None,
        )
        .await;

    assert_eq!(
        (
            reply.status,
            sharing.alex_list().await.as_array().unwrap().len()
        ),
        (StatusCode::SERVICE_UNAVAILABLE, 1)
    );
}

#[tokio::test]
async fn deleting_your_account_also_removes_your_shared_feedback_from_the_team() {
    let sharing = SharingHome::set_up().await;
    sharing.alex_shares("Dark mode").await;

    sharing
        .home
        .alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(sharing.team.messages_tim_sees().await, Vec::<String>::new());
}

#[tokio::test]
async fn deleting_the_household_also_removes_its_shared_feedback_from_the_team() {
    let sharing = SharingHome::set_up().await;
    sharing.alex_shares("Dark mode").await;

    sharing
        .home
        .alex
        .in_household(
            &sharing.home.household_id,
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert_eq!(sharing.team.messages_tim_sees().await, Vec::<String>::new());
}

#[tokio::test]
async fn deleting_still_reaches_the_inbox_the_feedback_was_sent_to_after_the_address_changes() {
    let mut sharing = SharingHome::set_up().await;
    let sent = sharing.alex_shares("Dark mode").await;
    sharing.restarts_with_a_new_team_address().await;

    sharing
        .home
        .as_alex(
            "DELETE",
            &format!("/api/feedback/{}", sent.body["id"].as_str().unwrap()),
            None,
        )
        .await;

    assert_eq!(
        sharing.addresses_asked_to_withdraw(),
        vec![FIRST_TEAM_ADDRESS.to_string()]
    );
}
