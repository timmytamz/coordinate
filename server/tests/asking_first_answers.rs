mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

async fn home_where_the_agent_asked_for_a_backup(clock: &MovableClock) -> TestHome {
    let home = TestHome::set_up_on(app_with_clock(clock).await).await;
    home.alex_agent_uses("download_backup", json!({})).await;
    home
}

#[tokio::test]
async fn an_ask_nobody_answers_runs_out_after_a_day() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = home_where_the_agent_asked_for_a_backup(&clock).await;
    clock.move_on(Duration::hours(25));

    let too_late = home.alex_answers(ALLOW).await;

    assert_eq!(too_late.status, StatusCode::CONFLICT);
    assert_eq!(states_of(&home.alex_asks().await), vec!["ran_out"]);
}

#[tokio::test]
async fn allow_once_lasts_thirty_minutes() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = home_where_the_agent_asked_for_a_backup(&clock).await;
    home.alex_answers(ALLOW).await;
    clock.move_on(Duration::minutes(31));

    let answer = home.alex_agent_uses("download_backup", json!({})).await;

    assert!(answer.is_error);
    assert_eq!(
        states_of(&home.alex_asks().await),
        vec!["waiting", "ran_out"]
    );
}

#[tokio::test]
async fn taking_it_back_before_the_agent_acts_stops_the_download() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = home_where_the_agent_asked_for_a_backup(&clock).await;
    home.alex_answers(ALLOW).await;

    let taken_back = home.alex_answers(TAKE_BACK).await;
    let answer = home.alex_agent_uses("download_backup", json!({})).await;

    assert_eq!(taken_back.status, StatusCode::OK);
    assert!(answer.is_error);
}

#[tokio::test]
async fn it_is_too_late_to_take_it_back_once_the_agent_has_acted() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses_once_allowed("download_backup", json!({}))
        .await;

    let taken_back = home.alex_answers(TAKE_BACK).await;

    assert_eq!(taken_back.status, StatusCode::CONFLICT);
    assert_eq!(states_of(&home.alex_asks().await), vec!["done"]);
}

#[tokio::test]
async fn nobody_else_in_the_household_sees_or_answers_your_agents_asks() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    home.alex_agent_uses("download_backup", json!({})).await;
    let ask_id = text_at(&home.alex_asks().await[0], &["id"]);

    let sams_list = asks_of(&sam, &home.household_id).await;
    let sam_allows = sam
        .in_household(
            &home.household_id,
            "POST",
            &format!("/api/asks/{ask_id}/allow"),
            None,
        )
        .await;

    assert!(sams_list.is_empty());
    assert_eq!(sam_allows.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_agent_key_on_the_web_address_waits_for_a_tap_too() {
    let home = TestHome::set_up().await;

    let download = home.as_alex("GET", "/api/backup", None).await;
    let invite = home
        .as_alex("POST", "/api/household/invite-link", None)
        .await;

    assert_eq!(
        (download.status, invite.status),
        (StatusCode::FORBIDDEN, StatusCode::FORBIDDEN)
    );
}

#[tokio::test]
async fn a_person_in_the_app_is_never_asked_to_allow_their_own_taps() {
    let home = TestHome::set_up().await;

    let download = home
        .alex
        .in_household(&home.household_id, "GET", "/api/backup", None)
        .await;

    assert_eq!(download.status, StatusCode::OK);
    assert!(home.alex_asks().await.is_empty());
}

#[tokio::test]
async fn said_no_stops_blocking_the_same_ask_after_an_hour() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let home = home_where_the_agent_asked_for_a_backup(&clock).await;
    home.alex_answers(REFUSE).await;
    clock.move_on(Duration::minutes(61));

    home.alex_agent_uses("download_backup", json!({})).await;

    assert_eq!(
        states_of(&home.alex_asks().await),
        vec!["waiting", "said_no"]
    );
}
