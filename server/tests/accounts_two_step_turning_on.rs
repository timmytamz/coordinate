mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn turning_on_two_step_sign_in_needs_your_password() {
    let home = HomeWithClock::set_up().await;

    let reply = home
        .alex
        .send(
            "POST",
            "/api/account/two-step/start",
            Some(json!({"password": WRONG_PASSWORD})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn starting_gives_a_key_and_an_address_for_the_authenticator_app() {
    let home = HomeWithClock::set_up().await;

    let reply = home.alex_starts_two_step().await;

    assert!(
        text_at(&reply.body, &["address"])
            .starts_with("otpauth://totp/Coordinate:alex%40example.com?secret=")
            && text_at(&reply.body, &["key"]).len() == 32
            && reply.body["picture"]
                .as_array()
                .is_some_and(|rows| rows.len() >= 21)
    );
}

#[tokio::test]
async fn two_step_stays_off_until_a_code_from_the_app_is_typed() {
    let home = HomeWithClock::set_up().await;
    home.alex_starts_two_step().await;

    let status = home.alex_two_step_status().await;

    assert_eq!(status, json!({"is_on": false, "backup_codes_left": 0}));
}

#[tokio::test]
async fn a_wrong_code_does_not_turn_it_on() {
    let home = HomeWithClock::set_up().await;
    home.alex_starts_two_step().await;

    let reply = home
        .alex
        .send(
            "POST",
            "/api/account/two-step/confirm",
            Some(json!({"code": "000000"})),
        )
        .await;
    let status = home.alex_two_step_status().await;

    assert_eq!(
        (reply.status, status["is_on"].clone()),
        (StatusCode::FORBIDDEN, json!(false))
    );
}

#[tokio::test]
async fn turning_it_on_gives_ten_different_backup_codes() {
    let home = HomeWithClock::set_up().await;

    let turned_on = home.alex_turns_on_two_step().await;
    let mut distinct = turned_on.backup_codes.clone();
    distinct.sort();
    distinct.dedup();

    assert_eq!(
        (distinct.len(), home.alex_two_step_status().await),
        (10, json!({"is_on": true, "backup_codes_left": 10}))
    );
}

#[tokio::test]
async fn turning_it_on_signs_out_your_other_devices_but_not_this_one() {
    let home = HomeWithClock::set_up().await;
    let laptop = Person::signs_in(&home.app, "Alex").await;

    home.alex_turns_on_two_step().await;
    let on_laptop = laptop.send("GET", "/api/account", None).await;
    let here = home.alex.send("GET", "/api/account", None).await;

    assert_eq!(
        (on_laptop.status, here.status),
        (StatusCode::UNAUTHORIZED, StatusCode::OK)
    );
}

#[tokio::test]
async fn starting_again_while_it_is_on_is_refused_so_the_app_keeps_working() {
    let home = HomeWithClock::set_up().await;
    home.alex_turns_on_two_step().await;

    let reply = home.alex_starts_two_step().await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn turning_it_off_needs_your_password_and_a_code() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;

    let without_code = home
        .alex
        .send(
            "POST",
            "/api/account/two-step/off",
            Some(json!({"password": PASSWORD, "code": "123456"})),
        )
        .await;
    let with_code = home
        .alex
        .send(
            "POST",
            "/api/account/two-step/off",
            Some(
                json!({"password": PASSWORD, "code": home.code_now(&turned_on.authenticator_key)}),
            ),
        )
        .await;

    assert_eq!(
        (
            without_code.status,
            with_code.status,
            home.alex_two_step_status().await["is_on"].clone()
        ),
        (StatusCode::FORBIDDEN, StatusCode::NO_CONTENT, json!(false))
    );
}

#[tokio::test]
async fn new_backup_codes_make_the_old_ones_stop_working() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    home.alex
        .send(
            "POST",
            "/api/account/two-step/backup-codes",
            Some(
                json!({"password": PASSWORD, "code": home.code_now(&turned_on.authenticator_key)}),
            ),
        )
        .await;

    let token = home.sign_in_token_for_alex().await;
    let reply = home
        .finish_sign_in(&token, &turned_on.backup_codes[0])
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn two_step_settings_need_you_to_be_signed_in() {
    let home = HomeWithClock::set_up().await;

    let reply = Visit::new(&home.app)
        .send("GET", "/api/account/two-step", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn codes_follow_world_time_even_when_the_server_clock_shows_sydney_time() {
    let world_time = MovableClock::at(SATURDAY_MORNING);
    let database = Database::in_memory().await.expect("database");
    let app = coordinate::app::build_app(
        database,
        SydneyWallClock {
            world_time: world_time.clone(),
        },
    )
    .await;
    let home = HomeWithClock::set_up_on(app, world_time).await;

    let started = home.alex_starts_two_step().await;
    let reply = home
        .alex
        .send(
            "POST",
            "/api/account/two-step/confirm",
            Some(json!({"code": home.code_now(&text_at(&started.body, &["key"]))})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::OK);
}
