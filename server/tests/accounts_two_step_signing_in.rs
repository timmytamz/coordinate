mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

#[tokio::test]
async fn with_two_step_on_a_password_alone_does_not_sign_you_in() {
    let home = HomeWithClock::set_up().await;
    home.alex_turns_on_two_step().await;

    let reply = sign_in(&home.app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(
        (
            reply.status,
            reply.session,
            reply.body["two_step_needed"].clone()
        ),
        (StatusCode::OK, None, json!(true))
    );
}

#[tokio::test]
async fn the_code_from_the_app_finishes_signing_in() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let token = home.sign_in_token_for_alex().await;

    let reply = home
        .finish_sign_in(&token, &home.code_now(&turned_on.authenticator_key))
        .await;

    assert_eq!(
        (reply.status, reply.session.is_some()),
        (StatusCode::OK, true)
    );
}

#[tokio::test]
async fn the_same_code_cannot_be_used_twice() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let code = home.code_now(&turned_on.authenticator_key);
    let first_token = home.sign_in_token_for_alex().await;
    home.finish_sign_in(&first_token, &code).await;
    let second_token = home.sign_in_token_for_alex().await;

    let reply = home.finish_sign_in(&second_token, &code).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_backup_code_works_once_and_then_is_used_up() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let first_token = home.sign_in_token_for_alex().await;
    let first = home
        .finish_sign_in(&first_token, &turned_on.backup_codes[3])
        .await;
    let second_token = home.sign_in_token_for_alex().await;

    let second = home
        .finish_sign_in(&second_token, &turned_on.backup_codes[3])
        .await;

    assert_eq!(
        (
            first.status,
            second.status,
            home.alex_two_step_status().await["backup_codes_left"].clone()
        ),
        (StatusCode::OK, StatusCode::UNAUTHORIZED, json!(9))
    );
}

#[tokio::test]
async fn a_sign_in_waiting_for_a_code_can_only_be_finished_once() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let token = home.sign_in_token_for_alex().await;
    home.finish_sign_in(&token, &turned_on.backup_codes[0])
        .await;

    let reply = home
        .finish_sign_in(&token, &turned_on.backup_codes[1])
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_sign_in_waiting_for_a_code_runs_out_after_five_minutes() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let token = home.sign_in_token_for_alex().await;
    home.clock.move_on(Duration::minutes(6));

    let reply = home
        .finish_sign_in(&token, &home.code_now(&turned_on.authenticator_key))
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn five_wrong_codes_pause_two_step_for_that_account_even_with_a_fresh_password_sign_in() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    let token = home.sign_in_token_for_alex().await;
    for wrong in ["111111", "222222", "333333", "444444", "555555"] {
        home.finish_sign_in(&token, wrong).await;
    }
    let fresh_token = home.sign_in_token_for_alex().await;

    let reply = home
        .finish_sign_in(&fresh_token, &home.code_now(&turned_on.authenticator_key))
        .await;

    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn a_made_up_sign_in_token_gets_nowhere() {
    let home = HomeWithClock::set_up().await;

    let reply = home.finish_sign_in("made-up-token", "123456").await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn resetting_a_forgotten_password_also_needs_a_two_step_code() {
    let home = HomeWithClock::set_up().await;
    let recovery_code = home.alex_recovery_code().await;
    let turned_on = home.alex_turns_on_two_step().await;

    let without_code = home.alex_resets_password(&recovery_code, None).await;
    let with_code = home
        .alex_resets_password(&recovery_code, Some(&turned_on.backup_codes[0]))
        .await;

    assert_eq!(
        (without_code.status, with_code.status),
        (StatusCode::UNAUTHORIZED, StatusCode::OK)
    );
}
