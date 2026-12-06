mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

async fn home_with_a_lemon() -> TestHome {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(lemons(2.0))).await;
    home
}

#[tokio::test]
async fn the_dashboard_can_save_some_of_an_item() {
    let home = home_with_a_lemon().await;

    let reply = home
        .as_alex(
            "POST",
            "/api/reservations",
            Some(saving("Lemon", 1.0, LEMON_TART)),
        )
        .await;

    assert_eq!(
        (reply.status, reply.body["saving"]["amount"].clone()),
        (StatusCode::CREATED, json!("1"))
    );
}

#[tokio::test]
async fn the_dashboard_lists_every_saving() {
    let home = home_with_a_lemon().await;
    home.as_alex(
        "POST",
        "/api/reservations",
        Some(saving("Lemon", 1.0, LEMON_TART)),
    )
    .await;

    let reply = home.as_alex("GET", "/api/reservations", None).await;

    assert_eq!(reply.body[0]["purpose"], json!(LEMON_TART));
}

#[tokio::test]
async fn the_dashboard_can_mark_a_saving_used() {
    let home = home_with_a_lemon().await;
    let saved = home
        .as_alex(
            "POST",
            "/api/reservations",
            Some(saving("Lemon", 1.0, LEMON_TART)),
        )
        .await;
    let saving_id = text_at(&saved.body, &["saving", "id"]);

    home.as_alex(
        "POST",
        &format!("/api/reservations/{saving_id}/used"),
        Some(json!({})),
    )
    .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(items.body[0]["quantity"], json!(1.0));
}

#[tokio::test]
async fn the_dashboard_can_free_a_saving() {
    let home = home_with_a_lemon().await;
    let saved = home
        .as_alex(
            "POST",
            "/api/reservations",
            Some(saving("Lemon", 1.0, LEMON_TART)),
        )
        .await;
    let saving_id = text_at(&saved.body, &["saving", "id"]);

    let reply = home
        .as_alex("DELETE", &format!("/api/reservations/{saving_id}"), None)
        .await;
    let items = home.as_alex("GET", "/api/items", None).await;

    assert_eq!(
        (reply.status, items.body[0]["free"].clone()),
        (StatusCode::NO_CONTENT, json!(2.0))
    );
}

#[tokio::test]
async fn saving_food_that_is_all_taken_is_a_conflict() {
    let home = home_with_a_lemon().await;
    home.as_alex(
        "POST",
        "/api/reservations",
        Some(saving("Lemon", 2.0, LEMON_TART)),
    )
    .await;

    let reply = home
        .as_alex(
            "POST",
            "/api/reservations",
            Some(saving("Lemon", 1.0, "tea")),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}
