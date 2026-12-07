mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn the_first_version_a_home_runs_is_noted_quietly_without_a_banner() {
    let home = UpdateHome::running(CURRENT_VERSION).await;

    home.someone_opens_coordinate().await;

    assert!(home.sams_update_banners().is_empty());
}

#[tokio::test]
async fn a_newer_version_tells_everyone_it_is_updating_to_the_latest_version() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    let banners = home.sams_update_banners();
    assert_eq!(
        (banners.len(), text_at(&banners[0], &["body"])),
        (
            1,
            "Coordinate v1.7.0 is ready. Tap to see what’s new.".to_string()
        )
    );
}

#[tokio::test]
async fn the_update_banner_opens_whats_new() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.sams_update_banners()[0]["url"], json!("/whats-new"));
}

#[tokio::test]
async fn a_version_is_announced_only_once_however_often_coordinate_is_opened() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.updates_to(NEXT_VERSION).await;

    home.someone_opens_coordinate().await;
    home.someone_opens_coordinate().await;
    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.sams_update_banners().len(), 1);
}

#[tokio::test]
async fn a_second_update_on_the_same_day_goes_to_the_inbox_without_another_banner() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    home.pings.clock_reaches("2026-12-05 15:00");
    home.updates_to("v1.8.0").await;
    home.someone_opens_coordinate().await;

    assert_eq!(
        (
            home.sams_update_banners().len(),
            home.sams_inbox_updates().await.len()
        ),
        (1, 2)
    );
}

#[tokio::test]
async fn an_update_the_next_day_sends_a_banner_again() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    home.pings.clock_reaches("2026-12-06 09:00");
    home.updates_to("v1.8.0").await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.sams_update_banners().len(), 2);
}

#[tokio::test]
async fn an_update_overnight_waits_quietly_in_the_inbox_for_someone_with_quiet_nights() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.pings
        .sam_changes_settings(json!({"quiet_overnight": true}))
        .await;
    home.pings.clock_reaches("2026-12-05 23:30");

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    assert_eq!(
        (
            home.sams_update_banners().len(),
            home.sams_inbox_updates().await.len()
        ),
        (0, 1)
    );
}

#[tokio::test]
async fn the_inbox_shows_the_update_with_its_version() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    let updates = home.sams_inbox_updates().await;
    assert_eq!(
        (
            text_at(&updates[0], &["title"]),
            text_at(&updates[0], &["detail"]),
            updates[0]["is_new"].clone()
        ),
        (
            UPDATING_TITLE.to_string(),
            "Coordinate v1.7.0".to_string(),
            json!(true)
        )
    );
}

#[tokio::test]
async fn going_back_to_an_older_version_announces_nothing() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;

    home.updates_to("v1.5.0").await;
    home.someone_opens_coordinate().await;

    assert!(home.sams_inbox_updates().await.is_empty());
}

#[tokio::test]
async fn a_development_copy_never_announces_an_update() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;

    home.updates_to("development").await;
    home.someone_opens_coordinate().await;

    assert!(home.sams_inbox_updates().await.is_empty());
}

#[tokio::test]
async fn everyone_in_the_home_with_banners_on_hears_about_the_update() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.pings
        .as_alex(
            "POST",
            "/api/notifications/devices",
            Some(home.pings.alexs_laptop.subscription("UTC")),
        )
        .await;

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.pings.push.everything_sent(), 2);
}

#[tokio::test]
async fn one_persons_broken_phone_doesnt_stop_everyone_else_hearing_about_the_update() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.alexs_stored_phone_is_broken().await;

    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.sams_update_banners().len(), 1);
}
