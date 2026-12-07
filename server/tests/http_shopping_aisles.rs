mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::TestHome;

async fn add(home: &TestHome, name: &str) -> Value {
    home.as_alex("POST", "/api/shopping", Some(json!({ "name": name })))
        .await
        .body
}

async fn move_to(home: &TestHome, entry: &Value, aisle: &str) -> support::Reply {
    let path = format!(
        "/api/shopping/{}/aisle",
        entry["id"].as_str().unwrap_or_default()
    );
    home.as_alex("PUT", &path, Some(json!({ "aisle": aisle })))
        .await
}

#[tokio::test]
async fn the_app_can_read_every_aisle_in_store_order_with_its_name() {
    let home = TestHome::set_up().await;

    let aisles = home.as_alex("GET", "/api/shopping/aisles", None).await.body;

    assert_eq!(
        aisles[0],
        json!({"aisle": "fruit_veg", "name": "Fruit & veg"})
    );
    assert_eq!(aisles[14], json!({"aisle": "other", "name": "Other"}));
}

#[tokio::test]
async fn a_person_can_move_something_to_another_aisle() {
    let home = TestHome::set_up().await;
    let spread = add(&home, "Mystery spread").await;

    let reply = move_to(&home, &spread, "breakfast").await;
    let list = home.as_alex("GET", "/api/shopping", None).await.body;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(list[0]["aisle"], json!("breakfast"));
}

#[tokio::test]
async fn an_unknown_aisle_is_refused() {
    let home = TestHome::set_up().await;
    let spread = add(&home, "Mystery spread").await;

    let reply = move_to(&home, &spread, "the_back_room").await;

    assert!(reply.status.is_client_error(), "{:?}", reply.status);
}

#[tokio::test]
async fn moving_to_another_aisle_can_be_undone() {
    let home = TestHome::set_up().await;
    let bread = add(&home, "Bread").await;
    move_to(&home, &bread, "pantry").await;
    let activity = home.as_alex("GET", "/api/activity", None).await.body;
    let latest_id = activity[0]["id"].as_str().unwrap_or_default().to_string();

    home.as_alex("POST", &format!("/api/activity/{latest_id}/undo"), None)
        .await;
    let list = home.as_alex("GET", "/api/shopping", None).await.body;

    assert_eq!(list[0]["aisle"], json!("bakery"));
}
