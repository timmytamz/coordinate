mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

const SENDER_DAILY_LIMIT: usize = 20;

async fn triage(team: &TeamSite, feedback_id: &str, changes: serde_json::Value) -> Reply {
    team.tim
        .send(
            "PATCH",
            &format!("{TEAM_INBOX}/{feedback_id}"),
            Some(changes),
        )
        .await
}

#[tokio::test]
async fn a_copy_with_no_admins_does_not_take_shared_feedback() {
    let closed = TeamSite::open_for("").await;

    let reply = closed.receives("Sort the fridge by date").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn shared_feedback_arrives_with_a_receipt_for_removing_it_later() {
    let team = TeamSite::open().await;

    let reply = team.receives("Sort the fridge by date").await;

    assert_eq!(
        (
            reply.status,
            reply.body["id"].is_string(),
            reply.body["removal_key"].is_string()
        ),
        (StatusCode::CREATED, true, true)
    );
}

#[tokio::test]
async fn shared_feedback_carrying_anything_extra_is_refused() {
    let team = TeamSite::open().await;
    let mut submission = team_submission("Hi");
    submission["household"] = json!("Our place");

    let reply = team.receives_from(SENDER_NETWORK, submission).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn blank_shared_feedback_is_refused() {
    let team = TeamSite::open().await;

    let reply = team.receives("   ").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn one_network_can_share_twenty_pieces_a_day() {
    let team = TeamSite::open().await;
    for number in 0..SENDER_DAILY_LIMIT {
        team.receives(&format!("Idea {number}")).await;
    }

    let reply = team.receives("One too many").await;

    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn the_receipt_removes_the_teams_copy_and_a_wrong_key_does_not() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Dark mode").await.body;
    let path = format!("{TEAM_INBOX}/{}", receipt["id"].as_str().unwrap());

    let wrong = Visit::new(&team.app)
        .with_header("x-coordinate-removal-key", "not-the-key")
        .send("DELETE", &path, None)
        .await;
    let right = Visit::new(&team.app)
        .with_header(
            "x-coordinate-removal-key",
            receipt["removal_key"].as_str().unwrap(),
        )
        .send("DELETE", &path, None)
        .await;

    assert_eq!(
        (wrong.status, right.status, team.messages_tim_sees().await),
        (
            StatusCode::NOT_FOUND,
            StatusCode::NO_CONTENT,
            Vec::<String>::new()
        )
    );
}

#[tokio::test]
async fn people_who_are_not_admins_cannot_see_the_inbox() {
    let team = TeamSite::open().await;
    team.receives("Dark mode").await;
    let sam = Person::signs_up(&team.app, "Sam").await;

    let reply = sam.send("GET", TEAM_INBOX, None).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_admin_sees_newest_first_with_counts_by_status() {
    let team = TeamSite::open().await;
    team.receives("First").await;
    team.clock.move_on(chrono::Duration::minutes(5));
    team.receives("Second").await;

    let inbox = team.inbox_for_tim("").await.body;

    assert_eq!(
        (
            inbox["items"][0]["message"].clone(),
            inbox["counts"]["new"].clone()
        ),
        (json!("Second"), json!(2))
    );
}

#[tokio::test]
async fn search_kind_and_tag_narrow_the_inbox() {
    let team = TeamSite::open().await;
    team.receives("Sort the fridge by date").await;
    let tagged = team.receives("Fridge photos please").await.body;
    team.receives("Dark mode").await;
    triage(
        &team,
        tagged["id"].as_str().unwrap(),
        json!({"tags": ["Fridge"]}),
    )
    .await;

    let found = team
        .inbox_for_tim("?search=FRIDGE&kind=idea&tag=fridge")
        .await
        .body;

    assert_eq!(found["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn done_items_leave_the_open_list_but_stay_under_done() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Dark mode").await.body;

    triage(
        &team,
        receipt["id"].as_str().unwrap(),
        json!({"status": "done"}),
    )
    .await;

    assert_eq!(
        (
            team.inbox_for_tim("").await.body["items"]
                .as_array()
                .unwrap()
                .len(),
            team.inbox_for_tim("?status=done").await.body["items"][0]["status"].clone()
        ),
        (0, json!("done"))
    );
}

#[tokio::test]
async fn tags_are_tidied_to_lower_case_without_repeats_or_blanks() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Dark mode").await.body;

    let reply = triage(
        &team,
        receipt["id"].as_str().unwrap(),
        json!({"tags": [" Look ", "look", "", "Night use"]}),
    )
    .await;

    assert_eq!(reply.body["tags"], json!(["look", "night use"]));
}

#[tokio::test]
async fn an_unknown_status_is_refused() {
    let team = TeamSite::open().await;
    let receipt = team.receives("Dark mode").await.body;

    let reply = triage(
        &team,
        receipt["id"].as_str().unwrap(),
        json!({"status": "maybe"}),
    )
    .await;

    assert!(reply.status.is_client_error());
}

#[tokio::test]
async fn the_spreadsheet_lists_what_the_filters_show_and_defuses_formulas() {
    let team = TeamSite::open().await;
    team.receives("=HYPERLINK(\"http://bad\")").await;

    let reply = team
        .tim
        .send(
            "GET",
            &format!("{TEAM_INBOX}/spreadsheet?status=everything"),
            None,
        )
        .await;

    assert_eq!(
        (
            reply
                .content_type
                .clone()
                .unwrap_or_default()
                .starts_with("text/csv"),
            reply
                .text
                .lines()
                .nth(1)
                .unwrap_or_default()
                .contains("\"'=HYPERLINK(\"\"http://bad\"\")\"")
        ),
        (true, true)
    );
}

#[tokio::test]
async fn shared_feedback_older_than_two_years_is_removed() {
    let team = TeamSite::open().await;
    team.receives("Old idea").await;
    team.clock.move_on(chrono::Duration::days(731));

    team.receives("New idea").await;

    let tim_two_years_on = Person::signs_in(&team.app, TEAM_ADMIN).await;
    assert_eq!(
        team.messages_seen_by(&tim_two_years_on).await,
        vec!["New idea".to_string()]
    );
}

#[tokio::test]
async fn the_dashboard_can_ask_whether_to_show_the_inbox() {
    let team = TeamSite::open().await;
    let sam = Person::signs_up(&team.app, "Sam").await;

    let for_tim = team
        .tim
        .send("GET", &format!("{TEAM_INBOX}/access"), None)
        .await;
    let for_sam = sam.send("GET", &format!("{TEAM_INBOX}/access"), None).await;

    assert_eq!(
        (
            for_tim.body["can_read_team_feedback"].clone(),
            for_sam.body["can_read_team_feedback"].clone()
        ),
        (json!(true), json!(false))
    );
}
