mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

const NEW_EMAIL: &str = "sam@example.com";

async fn sam_signs_up(home: &AddOnHome) -> Reply {
    Visit::new(&home.home.app)
        .send(
            "POST",
            "/api/account/sign-up",
            Some(json!({"name": "Sam", "email": NEW_EMAIL, "password": PASSWORD})),
        )
        .await
}

#[tokio::test]
async fn an_add_on_can_remove_an_account_without_its_password() {
    let home = AddOnHome::set_up().await;
    sam_signs_up(&home).await;

    let removed = add_on_removes_account(&home.home.app, NEW_EMAIL).await;
    let sign_in = sign_in(&home.home.app, NEW_EMAIL, PASSWORD).await;

    assert_eq!(
        (removed.status, sign_in.status),
        (StatusCode::NO_CONTENT, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn an_email_freed_by_an_add_on_can_make_a_new_account() {
    let home = AddOnHome::set_up().await;
    sam_signs_up(&home).await;
    add_on_removes_account(&home.home.app, NEW_EMAIL).await;

    let again = sam_signs_up(&home).await;

    assert_eq!(again.status, StatusCode::CREATED);
}

#[tokio::test]
async fn a_removed_account_is_signed_out_everywhere() {
    let home = AddOnHome::set_up().await;
    let session = sam_signs_up(&home).await.session.expect("session cookie");
    add_on_removes_account(&home.home.app, NEW_EMAIL).await;

    let account = Visit::new(&home.home.app)
        .with_session(&session)
        .send("GET", "/api/account", None)
        .await;

    assert_eq!(account.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_add_on_hears_when_it_removes_an_account() {
    let home = AddOnHome::set_up().await;
    sam_signs_up(&home).await;

    add_on_removes_account(&home.home.app, NEW_EMAIL).await;

    assert_eq!(home.add_on.deleted_accounts().len(), 1);
}
