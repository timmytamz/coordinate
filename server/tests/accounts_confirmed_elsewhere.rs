mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

const NEW_EMAIL: &str = "sam@example.com";

#[tokio::test]
async fn an_add_on_can_sign_in_someone_another_service_vouched_for() {
    let home = AddOnHome::set_up().await;

    let reply = vouch_for_sign_in(&home.home.app, &email_for("Alex")).await;
    let account = Visit::new(&home.home.app)
        .with_session(&reply.session.expect("session cookie"))
        .send("GET", "/api/account", None)
        .await;

    assert_eq!(
        (account.status, account.body["email"].clone()),
        (StatusCode::OK, json!(email_for("Alex")))
    );
}

#[tokio::test]
async fn with_two_step_on_a_vouched_sign_in_still_asks_for_the_code() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let app = app_with_add_on(&TestAddOn::default(), clock.clone()).await;
    let home = HomeWithClock::set_up_on(app, clock).await;
    home.alex_turns_on_two_step().await;

    let reply = vouch_for_sign_in(&home.app, &email_for("Alex")).await;

    assert_eq!(
        (reply.session, reply.body["two_step_needed"].clone()),
        (None, json!(true))
    );
}

#[tokio::test]
async fn an_add_on_can_make_an_account_for_a_new_email_with_a_recovery_code() {
    let home = AddOnHome::set_up().await;

    let reply = vouch_for_sign_up(&home.home.app, "Sam", NEW_EMAIL).await;

    assert_eq!(
        (
            reply.status,
            reply.session.is_some(),
            reply.body["recovery_code"].is_string()
        ),
        (StatusCode::CREATED, true, true)
    );
}

#[tokio::test]
async fn the_recovery_code_of_a_vouched_account_sets_its_first_password() {
    let home = AddOnHome::set_up().await;
    let made = vouch_for_sign_up(&home.home.app, "Sam", NEW_EMAIL).await;
    let recovery_code = text_at(&made.body, &["recovery_code"]);
    Visit::new(&home.home.app)
        .send(
            "POST",
            "/api/account/reset-password",
            Some(json!({"email": NEW_EMAIL, "recovery_code": recovery_code, "new_password": NEW_PASSWORD})),
        )
        .await;

    let reply = sign_in(&home.home.app, NEW_EMAIL, NEW_PASSWORD).await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn a_vouched_account_cannot_take_an_email_already_in_use() {
    let home = AddOnHome::set_up().await;

    let reply = vouch_for_sign_up(&home.home.app, "Someone", &email_for("Alex")).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_add_on_can_check_the_signed_in_persons_password() {
    let home = AddOnHome::set_up().await;

    let right = home
        .home
        .alex
        .send(
            "POST",
            PASSWORD_CHECK_ADDRESS,
            Some(json!({"password": PASSWORD})),
        )
        .await;
    let wrong = home
        .home
        .alex
        .send(
            "POST",
            PASSWORD_CHECK_ADDRESS,
            Some(json!({"password": WRONG_PASSWORD})),
        )
        .await;

    assert_eq!(
        (right.status, wrong.status),
        (StatusCode::NO_CONTENT, StatusCode::FORBIDDEN)
    );
}

#[tokio::test]
async fn an_add_on_hears_when_an_account_is_deleted() {
    let home = AddOnHome::set_up().await;

    home.home
        .alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(home.add_on.deleted_accounts().len(), 1);
}
