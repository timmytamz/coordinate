mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

fn food(name: &str, place: &str) -> Value {
    json!({"name": name, "place": place, "quantity": 1, "use_by": "2026-12-09"})
}

async fn stock_the_fridge(home: &TestHome) {
    for name in ["Milk", "Eggs"] {
        home.as_alex("POST", "/api/items", Some(food(name, "fridge")))
            .await;
    }
}

async fn clear_the_fridge(home: &TestHome) -> Value {
    home.as_alex("POST", "/api/items/clear", Some(json!({"place": "fridge"})))
        .await
        .body
}

async fn the_milk(home: &TestHome) -> Value {
    let items = home.as_alex("GET", "/api/items", None).await.body;
    items
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["name"] == json!("Milk"))
        .cloned()
        .expect("milk")
}

#[tokio::test]
async fn clearing_an_empty_pantry_clears_nothing() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/api/items/clear", Some(json!({"place": "pantry"})))
        .await;

    assert_eq!(reply.body, json!({"cleared": 0, "change_ids": []}));
}

#[tokio::test]
async fn clearing_a_place_that_does_not_exist_is_refused() {
    let home = TestHome::set_up().await;

    let reply = home
        .as_alex("POST", "/api/items/clear", Some(json!({"place": "garage"})))
        .await;

    assert!(reply.status.is_client_error());
}

#[tokio::test]
async fn clearing_our_fridge_leaves_another_households_fridge_alone() {
    let home = TestHome::set_up().await;
    let mums_house = home.alex.starts_household("Mum's house").await;
    home.alex
        .in_household(
            &mums_house.id,
            "POST",
            "/api/items",
            Some(food("Scones", "fridge")),
        )
        .await;
    stock_the_fridge(&home).await;

    clear_the_fridge(&home).await;
    let at_mums = home
        .alex
        .in_household(&mums_house.id, "GET", "/api/items", None)
        .await;

    assert_eq!(at_mums.body[0]["name"], json!("Scones"));
}

#[tokio::test]
async fn undoing_a_clear_puts_back_what_it_can_and_says_what_it_cannot() {
    let home = TestHome::set_up().await;
    stock_the_fridge(&home).await;
    let cleared = clear_the_fridge(&home).await;
    let first_change = cleared["change_ids"][0]
        .as_str()
        .expect("a change")
        .to_string();
    home.as_alex("POST", &format!("/api/activity/{first_change}/undo"), None)
        .await;

    let report = home
        .as_alex(
            "POST",
            "/api/activity/undo-many",
            Some(json!({"change_ids": cleared["change_ids"]})),
        )
        .await
        .body;

    assert_eq!(
        (
            report["undone"].as_array().map(Vec::len),
            report["not_undone"][0]["change_id"].clone(),
            report["not_undone"][0]["reason"].clone()
        ),
        (
            Some(1),
            json!(first_change),
            json!("That change was already undone")
        )
    );
}

#[tokio::test]
async fn undoing_a_change_nobody_made_is_reported_not_undone() {
    let home = TestHome::set_up().await;

    let report = home
        .as_alex(
            "POST",
            "/api/activity/undo-many",
            Some(json!({"change_ids": ["no-such-change"]})),
        )
        .await
        .body;

    assert_eq!(
        report["not_undone"][0]["change_id"],
        json!("no-such-change")
    );
}

#[tokio::test]
async fn moving_milk_to_the_freezer_keeps_its_amount_and_use_by_date() {
    let home = TestHome::set_up().await;
    stock_the_fridge(&home).await;
    let milk_id = text_at(&the_milk(&home).await, &["id"]);

    let moved = home
        .as_alex(
            "PATCH",
            &format!("/api/items/{milk_id}"),
            Some(json!({"place": "freezer"})),
        )
        .await
        .body;

    assert_eq!(
        (
            moved["place"].clone(),
            moved["quantity"].clone(),
            moved["use_by"].clone()
        ),
        (json!("freezer"), json!(1.0), json!("2026-12-09"))
    );
}

#[tokio::test]
async fn an_empty_use_by_date_clears_it() {
    let home = TestHome::set_up().await;
    stock_the_fridge(&home).await;
    let milk_id = text_at(&the_milk(&home).await, &["id"]);

    let changed = home
        .as_alex(
            "PATCH",
            &format!("/api/items/{milk_id}"),
            Some(json!({"use_by": null})),
        )
        .await
        .body;

    assert_eq!(changed["use_by"], json!(null));
}

#[tokio::test]
async fn renaming_an_item_to_nothing_is_refused() {
    let home = TestHome::set_up().await;
    stock_the_fridge(&home).await;
    let milk_id = text_at(&the_milk(&home).await, &["id"]);

    let reply = home
        .as_alex(
            "PATCH",
            &format!("/api/items/{milk_id}"),
            Some(json!({"name": "  "})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_negative_warning_amount_is_refused() {
    let home = TestHome::set_up().await;
    stock_the_fridge(&home).await;
    let milk_id = text_at(&the_milk(&home).await, &["id"]);

    let reply = home
        .as_alex(
            "PATCH",
            &format!("/api/items/{milk_id}"),
            Some(json!({"low_at": -1})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn something_already_bought_cannot_be_taken_off_the_list() {
    let home = TestHome::set_up().await;
    let bread = home
        .as_alex("POST", "/api/shopping", Some(json!({"name": "Bread"})))
        .await
        .body;
    let bread_id = text_at(&bread, &["id"]);
    home.as_alex("POST", &format!("/api/shopping/{bread_id}/bought"), None)
        .await;

    let reply = home
        .as_alex("DELETE", &format!("/api/shopping/{bread_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn clearing_the_whole_shopping_list_takes_both_sections() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/shopping", Some(json!({"name": "Bread"})))
        .await;
    home.as_alex(
        "POST",
        "/api/shopping",
        Some(json!({"name": "Rice", "section": "meal_prep"})),
    )
    .await;

    let cleared = home
        .as_alex("POST", "/api/shopping/clear", Some(json!({})))
        .await
        .body;
    let list = home.as_alex("GET", "/api/shopping", None).await.body;

    assert_eq!((cleared["cleared"].clone(), list), (json!(2), json!([])));
}

#[tokio::test]
async fn a_note_from_another_household_cannot_be_cleared() {
    let home = TestHome::set_up().await;
    let mums_house = home.alex.starts_household("Mum's house").await;
    home.alex
        .in_household(
            &mums_house.id,
            "POST",
            "/api/notes",
            Some(json!({"transcript": "Scones on Sunday"})),
        )
        .await;
    let mums_notes = home
        .alex
        .in_household(&mums_house.id, "GET", "/api/notes", None)
        .await
        .body;
    let note_id = text_at(&mums_notes[0], &["id"]);

    let reply = home
        .as_alex("DELETE", &format!("/api/notes/{note_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
