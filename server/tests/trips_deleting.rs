mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn deleting_a_trip_locks_its_guest_out_at_once() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    home.alex_on_trip(&trip_id, "DELETE", "", None).await;

    assert!(priya.sees_the_trip().await.status.is_client_error());
}

#[tokio::test]
async fn undoing_a_trip_delete_brings_the_trip_back_but_keeps_guests_out() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let deleted = home.alex_on_trip(&trip_id, "DELETE", "", None).await.body;

    home.as_alex(
        "POST",
        "/api/activity/undo-many",
        Some(json!({"change_ids": deleted["change_ids"]})),
    )
    .await;

    assert_eq!(
        (
            home.alex_sees_trip(&trip_id).await["name"].clone(),
            priya.sees_the_trip().await.status.is_client_error()
        ),
        (json!(BYRON), true)
    );
}

#[tokio::test]
async fn a_guest_cannot_delete_the_trip() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    let reply = priya
        .send("DELETE", &format!("/api/trips/{trip_id}"), None)
        .await;

    assert!(
        reply.status.is_client_error()
            && home.alex_sees_trip(&trip_id).await["name"] == json!(BYRON)
    );
}

#[tokio::test]
async fn a_trip_can_lose_its_end_date_to_become_a_one_day_event() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let changed = home
        .alex_on_trip(&trip_id, "PATCH", "", Some(json!({"ends_on": null})))
        .await;

    assert_eq!(changed.body["ends_on"], json!(null));
}

#[tokio::test]
async fn leaving_the_end_date_out_keeps_it() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let changed = home
        .alex_on_trip(&trip_id, "PATCH", "", Some(json!({"name": "Byron"})))
        .await;

    assert_eq!(changed.body["ends_on"], json!("2027-01-18"));
}
