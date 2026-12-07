mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn whats_new_shows_this_copys_version_and_each_releases_changes() {
    let home = UpdateHome::running(NEXT_VERSION).await;

    let whats_new = home.pings.as_sam("GET", "/api/whats-new", None).await.body;

    assert_eq!(
        whats_new["products"],
        json!([{
            "product": "Coordinate",
            "version": NEXT_VERSION,
            "releases": [{ "version": NEXT_VERSION, "released_at": null, "changes": [NEXT_CHANGE] }]
        }])
    );
}

#[tokio::test]
async fn the_version_names_every_part_of_this_copy() {
    let home = UpdateHome::running(NEXT_VERSION).await;

    let version = home.pings.as_sam("GET", "/api/version", None).await.body;

    assert_eq!(
        version,
        json!({ "build": "Coordinate v1.7.0", "products": [{ "product": "Coordinate", "version": NEXT_VERSION }] })
    );
}

#[tokio::test]
async fn an_add_on_adds_its_own_version_and_releases() {
    let mut home = UpdateHome::running(NEXT_VERSION).await;
    let add_on = TestAddOn::with_releases(add_on_releases());

    home.updates_with(coordinate_at(NEXT_VERSION), Some(Arc::new(add_on)))
        .await;
    let version = home.pings.as_sam("GET", "/api/version", None).await.body;

    assert_eq!(version["build"], json!("Coordinate v1.7.0, Extra v0.2.0"));
}

#[tokio::test]
async fn an_add_on_update_alone_counts_as_a_new_version() {
    let mut home = UpdateHome::running(NEXT_VERSION).await;
    home.updates_with(
        coordinate_at(NEXT_VERSION),
        Some(Arc::new(TestAddOn::with_releases(add_on_releases()))),
    )
    .await;
    home.someone_opens_coordinate().await;

    let mut newer_add_on = add_on_releases();
    newer_add_on.version = "v0.3.0".into();
    home.pings.clock_reaches("2026-12-06 09:00");
    home.updates_with(
        coordinate_at(NEXT_VERSION),
        Some(Arc::new(TestAddOn::with_releases(newer_add_on))),
    )
    .await;
    home.someone_opens_coordinate().await;

    assert_eq!(home.sams_update_banners().len(), 1);
}

#[tokio::test]
async fn someone_not_signed_in_cant_read_the_version() {
    let home = UpdateHome::running(NEXT_VERSION).await;

    let reply = Visit::new(&home.pings.home.app)
        .send("GET", "/api/whats-new", None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}
