mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

const IDEAS_BOARD: &str = "/api/ideas-board";

fn idea_for_the_board(message: &str) -> Value {
    json!({"kind": "idea", "message": message, "share_with_team": true, "show_on_board": true})
}

async fn alex_puts_on_board(sharing: &SharingHome, message: &str) -> String {
    let sent = sharing.alex_sends(idea_for_the_board(message)).await.body;
    sent["id"].as_str().unwrap().to_string()
}

async fn tim_approves_everything_waiting(sharing: &SharingHome) {
    let waiting = sharing.team.inbox_for_tim("?board=waiting").await.body;
    for item in waiting["items"].as_array().unwrap() {
        sharing
            .team
            .triage(item["id"].as_str().unwrap(), json!({"on_board": true}))
            .await;
    }
}

async fn alex_board(sharing: &SharingHome) -> Value {
    sharing.home.as_alex("GET", IDEAS_BOARD, None).await.body
}

async fn first_idea_id(sharing: &SharingHome) -> String {
    alex_board(sharing).await["ideas"][0]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn alex_votes(sharing: &SharingHome, idea_id: &str, method: &str) -> Reply {
    sharing
        .home
        .as_alex(method, &format!("{IDEAS_BOARD}/{idea_id}/vote"), None)
        .await
}

#[tokio::test]
async fn ticking_the_board_asks_the_team_to_show_it_publicly() {
    let sharing = SharingHome::set_up().await;

    let sent = sharing
        .alex_sends(idea_for_the_board("Dark mode"))
        .await
        .body;

    assert_eq!(
        (
            sent["asked_for_board"].clone(),
            sharing.what_the_team_was_sent()[0]["show_on_board"].clone()
        ),
        (json!(true), json!(true))
    );
}

#[tokio::test]
async fn the_board_cannot_be_asked_for_without_sending_to_the_team() {
    let sharing = SharingHome::set_up().await;

    let reply = sharing
        .alex_sends(json!({"kind": "idea", "message": "Dark mode", "show_on_board": true}))
        .await;

    assert_eq!(
        (reply.status, sharing.what_the_team_was_sent().len()),
        (StatusCode::UNPROCESSABLE_ENTITY, 0)
    );
}

#[tokio::test]
async fn an_idea_shows_on_every_homes_board_once_tim_approves_it() {
    let sharing = SharingHome::set_up().await;
    alex_puts_on_board(&sharing, "Dark mode").await;

    tim_approves_everything_waiting(&sharing).await;

    assert_eq!(
        alex_board(&sharing).await["ideas"][0]["message"],
        json!("Dark mode")
    );
}

#[tokio::test]
async fn each_person_in_a_home_has_their_own_vote() {
    let sharing = SharingHome::set_up().await;
    alex_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;
    let idea = first_idea_id(&sharing).await;
    let sam = sharing.home.sam_joins().await;
    alex_votes(&sharing, &idea, "POST").await;
    alex_votes(&sharing, &idea, "POST").await;

    let sams_vote = sam
        .in_household(
            &sharing.home.household_id,
            "POST",
            &format!("{IDEAS_BOARD}/{idea}/vote"),
            None,
        )
        .await;

    assert_eq!(sams_vote.body, json!({"votes": 2, "has_my_vote": true}));
}

#[tokio::test]
async fn a_vote_can_be_taken_back() {
    let sharing = SharingHome::set_up().await;
    alex_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;
    let idea = first_idea_id(&sharing).await;
    alex_votes(&sharing, &idea, "POST").await;

    alex_votes(&sharing, &idea, "DELETE").await;

    assert_eq!(
        (
            alex_board(&sharing).await["ideas"][0]["votes"].clone(),
            alex_board(&sharing).await["ideas"][0]["has_my_vote"].clone()
        ),
        (json!(0), json!(false))
    );
}

#[tokio::test]
async fn voting_on_an_idea_that_is_not_on_the_board_says_so() {
    let sharing = SharingHome::set_up().await;

    let reply = alex_votes(&sharing, "no-such-idea", "POST").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_sender_can_take_their_idea_off_the_board_and_keep_it_in_the_inbox() {
    let sharing = SharingHome::set_up().await;
    let feedback_id = alex_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;

    let reply = sharing
        .home
        .as_alex(
            "DELETE",
            &format!("/api/feedback/{feedback_id}/board"),
            None,
        )
        .await;

    assert_eq!(
        (
            reply.body["asked_for_board"].clone(),
            alex_board(&sharing).await["ideas"]
                .as_array()
                .unwrap()
                .len(),
            sharing.team.messages_tim_sees().await
        ),
        (json!(false), 0, vec!["Dark mode".to_string()])
    );
}

#[tokio::test]
async fn deleting_the_feedback_also_takes_it_off_the_board() {
    let sharing = SharingHome::set_up().await;
    let feedback_id = alex_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;

    sharing
        .home
        .as_alex("DELETE", &format!("/api/feedback/{feedback_id}"), None)
        .await;

    assert_eq!(
        alex_board(&sharing).await["ideas"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test]
async fn the_board_explains_when_the_team_cannot_be_reached() {
    let sharing = SharingHome::set_up().await;
    sharing.team_goes_offline();

    let reply = sharing.home.as_alex("GET", IDEAS_BOARD, None).await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            json!("The ideas board can't be reached right now. Please try again soon.")
        )
    );
}

#[tokio::test]
async fn deleting_your_account_takes_back_your_votes() {
    let sharing = SharingHome::set_up().await;
    let mut from_another_home = team_submission("Dark mode");
    from_another_home["show_on_board"] = json!(true);
    sharing
        .team
        .receives_from(SENDER_NETWORK, from_another_home)
        .await;
    tim_approves_everything_waiting(&sharing).await;
    let idea = first_idea_id(&sharing).await;
    alex_votes(&sharing, &idea, "POST").await;

    sharing
        .home
        .alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    let board = Visit::new(&sharing.team.app)
        .send("GET", "/api/team-feedback/board", None)
        .await
        .body;
    assert_eq!(board["ideas"][0]["votes"], json!(0));
}

#[tokio::test]
async fn the_board_explains_when_the_team_site_has_no_board_switched_on() {
    let sharing = SharingHome::set_up_with(TeamSite::open_for("").await).await;

    let reply = sharing.home.as_alex("GET", IDEAS_BOARD, None).await;

    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
}
