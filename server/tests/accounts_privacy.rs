mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::{Value, json};
use support::*;

const IPHONE_SAFARI: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const WINDOWS_CHROME: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

async fn signs_in_on(home: &HomeWithClock, browser: &str) -> Person {
    let reply = Visit::new(&home.app)
        .with_header("user-agent", browser)
        .send(
            "POST",
            "/api/account/sign-in",
            Some(json!({"email": email_for("Alex"), "password": PASSWORD})),
        )
        .await;
    Person {
        app: home.app.clone(),
        session: reply.session.expect("session cookie"),
        address: HOME_ADDRESS.to_string(),
    }
}

fn names_of(devices: &Value) -> Vec<(String, bool)> {
    devices
        .as_array()
        .expect("devices")
        .iter()
        .map(|device| {
            (
                text_at(device, &["name"]),
                device["is_this_device"] == json!(true),
            )
        })
        .collect()
}

fn activity_of(activity: &Value) -> Vec<String> {
    activity
        .as_array()
        .expect("activity")
        .iter()
        .map(|entry| text_at(entry, &["what"]))
        .collect()
}

#[tokio::test]
async fn your_devices_are_named_in_plain_words_with_this_one_marked() {
    let home = HomeWithClock::set_up().await;
    let phone = signs_in_on(&home, IPHONE_SAFARI).await;
    home.clock.move_on(Duration::hours(2));
    signs_in_on(&home, WINDOWS_CHROME).await;

    let devices = phone.send("GET", "/api/account/devices", None).await.body;

    assert_eq!(
        names_of(&devices),
        [
            ("Chrome on Windows".to_string(), false),
            ("Safari on iPhone".to_string(), true),
            ("Unknown device".to_string(), false)
        ]
    );
}

#[tokio::test]
async fn signing_out_one_device_leaves_the_others_signed_in() {
    let home = HomeWithClock::set_up().await;
    let phone = signs_in_on(&home, IPHONE_SAFARI).await;
    let laptop = signs_in_on(&home, WINDOWS_CHROME).await;
    let devices = phone.send("GET", "/api/account/devices", None).await.body;
    let laptop_id = text_at(&devices[0], &["id"]);

    let reply = phone
        .send("DELETE", &format!("/api/account/devices/{laptop_id}"), None)
        .await;

    assert_eq!(
        (
            reply.status,
            laptop.send("GET", "/api/account", None).await.status,
            home.alex.send("GET", "/api/account", None).await.status
        ),
        (
            StatusCode::NO_CONTENT,
            StatusCode::UNAUTHORIZED,
            StatusCode::OK
        )
    );
}

#[tokio::test]
async fn you_cannot_sign_out_someone_elses_device() {
    let home = HomeWithClock::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    let devices = home
        .alex
        .send("GET", "/api/account/devices", None)
        .await
        .body;
    let alex_device = text_at(&devices[0], &["id"]);

    let reply = sam
        .send(
            "DELETE",
            &format!("/api/account/devices/{alex_device}"),
            None,
        )
        .await;

    assert_eq!(
        (
            reply.status,
            home.alex.send("GET", "/api/account", None).await.status
        ),
        (StatusCode::NOT_FOUND, StatusCode::OK)
    );
}

#[tokio::test]
async fn signing_out_everywhere_else_keeps_only_this_device() {
    let home = HomeWithClock::set_up().await;
    let laptop = signs_in_on(&home, WINDOWS_CHROME).await;

    home.alex
        .send("POST", "/api/account/sign-out-others", None)
        .await;
    let devices = home
        .alex
        .send("GET", "/api/account/devices", None)
        .await
        .body;

    assert_eq!(
        (
            names_of(&devices).len(),
            laptop.send("GET", "/api/account", None).await.status
        ),
        (1, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn security_activity_shows_sign_ins_wrong_passwords_and_two_step_changes_newest_first() {
    let home = HomeWithClock::set_up().await;
    sign_in(&home.app, &email_for("Alex"), WRONG_PASSWORD).await;
    home.clock.move_on(Duration::minutes(1));
    signs_in_on(&home, IPHONE_SAFARI).await;
    home.clock.move_on(Duration::minutes(1));
    home.alex_turns_on_two_step().await;

    let activity = home
        .alex
        .send("GET", "/api/account/security-activity", None)
        .await
        .body;

    assert_eq!(
        activity_of(&activity),
        ["two_step_on", "signed_in", "wrong_password", "signed_up"]
    );
}

#[tokio::test]
async fn security_activity_is_kept_for_30_days() {
    let home = HomeWithClock::set_up().await;
    home.clock.move_on(Duration::days(31));
    let phone = signs_in_on(&home, IPHONE_SAFARI).await;

    let activity = phone
        .send("GET", "/api/account/security-activity", None)
        .await
        .body;

    assert_eq!(activity_of(&activity), ["signed_in"]);
}

#[tokio::test]
async fn you_never_see_someone_elses_security_activity() {
    let home = HomeWithClock::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    sign_in(&home.app, &email_for("Alex"), WRONG_PASSWORD).await;

    let activity = sam
        .send("GET", "/api/account/security-activity", None)
        .await
        .body;

    assert_eq!(activity_of(&activity), ["signed_up"]);
}

#[tokio::test]
async fn your_data_download_has_your_account_devices_and_activity() {
    let home = HomeWithClock::set_up().await;
    home.alex.starts_household("Our place").await;

    let reply = home.alex.send("GET", "/api/account/my-data", None).await;

    assert_eq!(
        (
            reply.body["account"]["email"].clone(),
            reply.body["households"][0]["name"].clone(),
            reply.body["devices"].as_array().map(Vec::len),
            reply.body["security_activity"][0]["what"].clone(),
            reply
                .content_disposition
                .is_some_and(|value| value.contains("attachment"))
        ),
        (
            json!("alex@example.com"),
            json!("Our place"),
            Some(1),
            json!("signed_up"),
            true
        )
    );
}

#[tokio::test]
async fn your_data_download_never_holds_passwords_keys_or_codes() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;

    let reply = home.alex.send("GET", "/api/account/my-data", None).await;

    assert!(
        !reply.text.contains(&turned_on.authenticator_key)
            && !reply.text.contains(&turned_on.backup_codes[0])
            && !reply.text.contains("argon2")
            && !reply.text.contains(&home.alex.session)
    );
}

#[tokio::test]
async fn deleting_your_account_also_deletes_its_security_activity_and_two_step() {
    let home = HomeWithClock::set_up().await;
    let turned_on = home.alex_turns_on_two_step().await;
    home.alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD, "code": turned_on.backup_codes[0]})),
        )
        .await;
    let again = Person::signs_up(&home.app, "Alex").await;

    let activity = again
        .send("GET", "/api/account/security-activity", None)
        .await
        .body;
    let two_step = again.send("GET", "/api/account/two-step", None).await.body;

    assert_eq!(
        (activity_of(&activity), two_step["is_on"].clone()),
        (vec!["signed_up".to_string()], json!(false))
    );
}

#[tokio::test]
async fn with_two_step_on_deleting_your_account_needs_a_code_too() {
    let home = HomeWithClock::set_up().await;
    home.alex_turns_on_two_step().await;

    let reply = home
        .alex
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(
        (
            reply.status,
            home.alex.send("GET", "/api/account", None).await.status
        ),
        (StatusCode::FORBIDDEN, StatusCode::OK)
    );
}
