mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

const BOARD: &str = "/api/team-feedback/board";

fn board_request(message: &str) -> Value {
    let mut submission = team_submission(message);
    submission["show_on_board"] = json!(true);
    submission
}

async fn approved(team: &TeamSite, message: &str) -> String {
    let receipt = team
        .receives_from(SENDER_NETWORK, board_request(message))
        .await
        .body;
    let id = receipt["id"].as_str().unwrap().to_string();
    team.triage(&id, json!({"on_board": true})).await;
    id
}

async fn board_for(team: &TeamSite, voter: &str, query: &str) -> Value {
    Visit::new(&team.app)
        .with_header("x-coordinate-voter", voter)
        .send("GET", &format!("{BOARD}{query}"), None)
        .await
        .body
}

async fn vote(team: &TeamSite, voter: &str, idea_id: &str, method: &str) -> Reply {
    Visit::new(&team.app)
        .with_header("x-coordinate-voter", voter)
        .send(method, &format!("{BOARD}/{idea_id}/vote"), None)
        .await
}

fn messages_on(board: &Value) -> Vec<String> {
    board["ideas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|idea| idea["message"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn feedback_that_did_not_ask_for_the_board_can_never_be_put_there() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Private thought").await.body;

    let reply = team
        .triage(receipt["id"].as_str().unwrap(), json!({"on_board": true}))
        .await;

    assert_eq!(
        (
            reply.status,
            messages_on(&board_for(&team, "voter-a", "").await)
        ),
        (StatusCode::UNPROCESSABLE_ENTITY, Vec::<String>::new())
    );
}

#[tokio::test]
async fn feedback_asking_for_the_board_shows_only_after_tim_approves() {
    let team = TeamSite::open().await;
    let receipt = team
        .receives_from(SENDER_NETWORK, board_request("Dark mode"))
        .await
        .body;
    let before = messages_on(&board_for(&team, "voter-a", "").await);

    team.triage(receipt["id"].as_str().unwrap(), json!({"on_board": true}))
        .await;

    assert_eq!(
        (before, messages_on(&board_for(&team, "voter-a", "").await)),
        (vec![], vec!["Dark mode".to_string()])
    );
}

#[tokio::test]
async fn the_board_shows_no_reply_email_and_only_the_month_it_was_shared() {
    let team = TeamSite::open().await;
    let mut submission = board_request("Dark mode");
    submission["reply_email"] = json!("sam@example.com");
    let receipt = team.receives_from(SENDER_NETWORK, submission).await.body;
    team.triage(receipt["id"].as_str().unwrap(), json!({"on_board": true}))
        .await;

    let board = board_for(&team, "voter-a", "").await;

    assert_eq!(
        (
            board.to_string().contains("sam@example.com"),
            board["ideas"][0]["shared_month"].clone()
        ),
        (false, json!("2026-12"))
    );
}

#[tokio::test]
async fn each_voter_counts_once_and_can_take_their_vote_back() {
    let team = TeamSite::open().await;
    let idea = approved(&team, "Dark mode").await;
    vote(&team, "voter-a", &idea, "POST").await;
    vote(&team, "voter-a", &idea, "POST").await;
    vote(&team, "voter-b", &idea, "POST").await;

    let taken_back = vote(&team, "voter-b", &idea, "DELETE").await;

    assert_eq!(
        (
            taken_back.body["votes"].clone(),
            board_for(&team, "voter-a", "").await["ideas"][0]["has_my_vote"].clone()
        ),
        (json!(1), json!(true))
    );
}

#[tokio::test]
async fn the_most_wanted_ideas_come_first() {
    let team = TeamSite::open().await;
    let quiet = approved(&team, "Quiet idea").await;
    let popular = approved(&team, "Popular idea").await;
    vote(&team, "voter-a", &popular, "POST").await;
    vote(&team, "voter-b", &popular, "POST").await;
    vote(&team, "voter-a", &quiet, "POST").await;

    let board = board_for(&team, "voter-a", "?sort=votes").await;

    assert_eq!(
        messages_on(&board),
        vec!["Popular idea".to_string(), "Quiet idea".to_string()]
    );
}

#[tokio::test]
async fn finished_ideas_move_to_their_own_list() {
    let team = TeamSite::open().await;
    let idea = approved(&team, "Dark mode").await;

    team.triage(&idea, json!({"status": "done"})).await;

    assert_eq!(
        (
            messages_on(&board_for(&team, "voter-a", "").await),
            messages_on(&board_for(&team, "voter-a", "?sort=finished").await)
        ),
        (Vec::<String>::new(), vec!["Dark mode".to_string()])
    );
}

#[tokio::test]
async fn ideas_not_on_the_board_cannot_be_voted_on() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Private thought").await.body;

    let reply = vote(&team, "voter-a", receipt["id"].as_str().unwrap(), "POST").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_vote_needs_a_voter() {
    let team = TeamSite::open().await;
    let idea = approved(&team, "Dark mode").await;

    let reply = Visit::new(&team.app)
        .send("POST", &format!("{BOARD}/{idea}/vote"), None)
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_sender_can_take_their_idea_off_the_board_with_its_receipt() {
    let team = TeamSite::open().await;
    let receipt = team
        .receives_from(SENDER_NETWORK, board_request("Dark mode"))
        .await
        .body;
    let id = receipt["id"].as_str().unwrap();
    team.triage(id, json!({"on_board": true})).await;

    Visit::new(&team.app)
        .with_header(
            "x-coordinate-removal-key",
            receipt["removal_key"].as_str().unwrap(),
        )
        .send("DELETE", &format!("{TEAM_INBOX}/{id}/board"), None)
        .await;

    assert_eq!(
        messages_on(&board_for(&team, "voter-a", "").await),
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn forgetting_a_voter_removes_all_their_votes() {
    let team = TeamSite::open().await;
    let idea = approved(&team, "Dark mode").await;
    vote(&team, "voter-a", &idea, "POST").await;

    Visit::new(&team.app)
        .with_header("x-coordinate-voter", "voter-a")
        .send("DELETE", &format!("{BOARD}/votes"), None)
        .await;

    assert_eq!(
        board_for(&team, "voter-b", "").await["ideas"][0]["votes"],
        json!(0)
    );
}

#[tokio::test]
async fn tim_sees_what_is_waiting_for_the_board_and_any_contact_details_spotted() {
    let team = TeamSite::open().await;
    team.receives_from(
        SENDER_NETWORK,
        board_request("Call me on 0412 345 678 about it"),
    )
    .await;
    team.receives("Private thought").await;

    let waiting = team.inbox_for_tim("?board=waiting").await.body;

    assert_eq!(
        (
            waiting["items"].as_array().unwrap().len(),
            waiting["items"][0]["may_contain_contact_details"].clone()
        ),
        (1, json!(true))
    );
}
