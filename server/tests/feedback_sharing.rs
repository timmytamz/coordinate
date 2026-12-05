mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn feedback_stays_in_the_home_unless_the_person_ticks_share() {
    let sharing = SharingHome::set_up().await;

    sharing
        .alex_sends(json!({"kind": "idea", "message": "Sort the fridge by date"}))
        .await;

    assert_eq!(
        (
            sharing.what_the_team_was_sent().len(),
            sharing.alex_list().await[0]["team_sharing"].clone()
        ),
        (0, json!("only_here"))
    );
}

#[tokio::test]
async fn ticked_feedback_reaches_the_team_inbox() {
    let sharing = SharingHome::set_up().await;

    let reply = sharing.alex_shares("Sort the fridge by date").await;

    assert_eq!(
        (
            reply.status,
            reply.body["team_sharing"].clone(),
            sharing.team.messages_tim_sees().await
        ),
        (
            StatusCode::CREATED,
            json!("sent_to_team"),
            vec!["Sort the fridge by date".to_string()]
        )
    );
}

#[tokio::test]
async fn only_the_kind_words_version_and_typed_email_leave_the_home() {
    let sharing = SharingHome::set_up().await;

    sharing
        .alex_sends(json!({"kind": "broken", "message": "Chore tile stuck on 3", "share_with_team": true, "reply_email": " Alex.Reply@Example.com "}))
        .await;

    let sent = &sharing.what_the_team_was_sent()[0];
    assert_eq!(
        sent,
        &json!({"kind": "broken", "message": "Chore tile stuck on 3", "reply_email": "alex.reply@example.com", "app_version": env!("CARGO_PKG_VERSION")})
    );
}

#[tokio::test]
async fn the_account_email_is_never_added_when_no_reply_email_is_typed() {
    let sharing = SharingHome::set_up().await;

    sharing.alex_shares("Love the week strip").await;

    assert_eq!(
        sharing.what_the_team_was_sent()[0]["reply_email"],
        json!(null)
    );
}

#[tokio::test]
async fn a_reply_email_that_does_not_look_right_stops_the_send_and_saves_nothing() {
    let sharing = SharingHome::set_up().await;

    let reply = sharing
        .alex_sends(json!({"kind": "idea", "message": "Hi", "share_with_team": true, "reply_email": "tim@"}))
        .await;

    assert_eq!(
        (
            reply.status,
            sharing.alex_list().await,
            sharing.what_the_team_was_sent().len()
        ),
        (StatusCode::UNPROCESSABLE_ENTITY, json!([]), 0)
    );
}

#[tokio::test]
async fn a_reply_email_without_sharing_is_refused_so_it_is_never_kept_by_mistake() {
    let sharing = SharingHome::set_up().await;

    let reply = sharing
        .alex_sends(json!({"kind": "idea", "message": "Hi", "reply_email": "alex@example.com"}))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn when_the_team_cannot_be_reached_the_feedback_is_still_saved_here() {
    let sharing = SharingHome::set_up().await;
    sharing.team_goes_offline();

    let reply = sharing.alex_shares("Sort the fridge by date").await;

    assert_eq!(
        (
            reply.status,
            reply.body["team_sharing"].clone(),
            sharing.alex_list().await[0]["message"].clone()
        ),
        (
            StatusCode::CREATED,
            json!("could_not_reach_team"),
            json!("Sort the fridge by date")
        )
    );
}

#[tokio::test]
async fn trying_again_later_sends_it_with_the_reply_email_first_typed() {
    let sharing = SharingHome::set_up().await;
    sharing.team_goes_offline();
    let sent = sharing
        .alex_sends(json!({"kind": "idea", "message": "Dark mode", "share_with_team": true, "reply_email": "alex@example.com"}))
        .await;
    sharing.team_comes_back();

    let retried = sharing
        .home
        .as_alex(
            "POST",
            &format!("/api/feedback/{}/share", sent.body["id"].as_str().unwrap()),
            Some(json!({})),
        )
        .await;

    assert_eq!(
        (
            retried.body["team_sharing"].clone(),
            sharing.what_the_team_was_sent()[0]["reply_email"].clone()
        ),
        (json!("sent_to_team"), json!("alex@example.com"))
    );
}

#[tokio::test]
async fn feedback_kept_only_here_can_be_shared_later() {
    let sharing = SharingHome::set_up().await;
    let sent = sharing
        .alex_sends(json!({"kind": "praise", "message": "Love the week strip"}))
        .await;

    sharing
        .home
        .as_alex(
            "POST",
            &format!("/api/feedback/{}/share", sent.body["id"].as_str().unwrap()),
            Some(json!({"reply_email": "alex@example.com"})),
        )
        .await;

    assert_eq!(
        sharing.team.messages_tim_sees().await,
        vec!["Love the week strip".to_string()]
    );
}

#[tokio::test]
async fn sharing_the_same_feedback_twice_sends_it_once() {
    let sharing = SharingHome::set_up().await;
    let sent = sharing.alex_shares("Dark mode").await;
    let path = format!("/api/feedback/{}/share", sent.body["id"].as_str().unwrap());

    sharing.home.as_alex("POST", &path, Some(json!({}))).await;

    assert_eq!(sharing.what_the_team_was_sent().len(), 1);
}

#[tokio::test]
async fn nobody_can_share_someone_elses_feedback() {
    let sharing = SharingHome::set_up().await;
    let sent = sharing
        .alex_sends(json!({"kind": "idea", "message": "Private thought"}))
        .await;
    let (_, sam_key) = sharing.home.invite_sam().await;

    let reply = sharing
        .home
        .with_key(
            &sam_key,
            "POST",
            &format!("/api/feedback/{}/share", sent.body["id"].as_str().unwrap()),
            Some(json!({})),
        )
        .await;

    assert_eq!(
        (reply.status, sharing.what_the_team_was_sent().len()),
        (StatusCode::NOT_FOUND, 0)
    );
}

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
