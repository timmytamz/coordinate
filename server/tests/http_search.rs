mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

fn titles_and_kinds(found: &Value) -> Vec<(String, String)> {
    found
        .as_array()
        .into_iter()
        .flatten()
        .map(|result| (text_at(result, &["title"]), text_at(result, &["kind"])))
        .collect()
}

async fn alex_searches(home: &TestHome, query: &str) -> Value {
    home.as_alex("GET", &format!("/api/search?q={query}"), None)
        .await
        .body
}

#[tokio::test]
async fn search_finds_food_chores_shopping_notes_and_meals() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/items",
        Some(json!({"name": "Basil pesto", "place": "fridge"})),
    )
    .await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Water the basil"})),
    )
    .await;
    home.as_alex(
        "POST",
        "/api/shopping",
        Some(json!({"name": "Fresh basil"})),
    )
    .await;
    home.as_alex(
        "POST",
        "/api/notes",
        Some(json!({"transcript": "We need basil", "summary": "Grow basil on the balcony"})),
    )
    .await;
    home.alex_agent_uses(
        "plan_meals",
        json!({"meals": [{"day": "2026-12-06", "dish": "Basil pasta"}]}),
    )
    .await;

    let found = alex_searches(&home, "basil").await;

    assert_eq!(titles_and_kinds(&found).len(), 5, "{found}");
}

#[tokio::test]
async fn search_finds_people_by_name() {
    let home = TestHome::set_up().await;

    let found = alex_searches(&home, "alxe").await;

    assert_eq!(
        titles_and_kinds(&found),
        vec![("Alex".to_string(), "person".to_string())]
    );
}

#[tokio::test]
async fn things_already_bought_are_not_on_the_list_any_more() {
    let home = TestHome::set_up().await;
    let entry = home
        .as_alex("POST", "/api/shopping", Some(json!({"name": "Bin bags"})))
        .await
        .body;
    home.as_alex(
        "POST",
        &format!("/api/shopping/{}/bought", text_at(&entry, &["id"])),
        None,
    )
    .await;

    let found = alex_searches(&home, "bin%20bags").await;

    assert_eq!(found, json!([]));
}

#[tokio::test]
async fn search_never_shows_another_households_things() {
    let home = TestHome::set_up().await;
    let mums_house = home.alex.starts_household("Mum's house").await;
    home.alex
        .in_household(
            &mums_house.id,
            "POST",
            "/api/items",
            Some(json!({"name": "Scones", "place": "pantry"})),
        )
        .await;

    let found = alex_searches(&home, "scones").await;

    assert_eq!(found, json!([]));
}

#[tokio::test]
async fn search_needs_someone_signed_in() {
    let home = TestHome::set_up().await;

    let reply = home.anonymous("GET", "/api/search?q=milk", None).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_closest_match_comes_first() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/items",
        Some(json!({"name": "Milk chocolate", "place": "pantry"})),
    )
    .await;
    home.as_alex("POST", "/api/items", Some(milk())).await;

    let found = alex_searches(&home, "milk").await;

    assert_eq!(text_at(&found[0], &["title"]), "Milk");
}

async fn first_detail_for(home: &TestHome, query: &str) -> String {
    text_at(&alex_searches(home, query).await[0], &["detail"])
}

#[tokio::test]
async fn food_says_where_it_is_and_how_much_is_left() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/items",
        Some(json!({"name": "Rice", "place": "pantry", "quantity": 2, "unit": "kg"})),
    )
    .await;

    assert_eq!(first_detail_for(&home, "rice").await, "Pantry · 2 kg");
}

#[tokio::test]
async fn shopping_says_which_list_it_is_on() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/shopping", Some(json!({"name": "Dish soap"})))
        .await;

    assert_eq!(
        first_detail_for(&home, "dish%20soap").await,
        "Shopping · Everyday"
    );
}

#[tokio::test]
async fn a_chore_says_when_it_is_and_who_does_it() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/chores", Some(json!({"title": "Mow the lawn", "starts_at": "2026-12-06T09:00:00", "assignee_id": home.alex_id}))).await;

    assert_eq!(
        first_detail_for(&home, "mow").await,
        "Chore · Sun 6 Dec · Alex"
    );
}

#[tokio::test]
async fn a_chore_with_no_time_says_so() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/chores",
        Some(json!({"title": "Fix the gate"})),
    )
    .await;

    assert_eq!(
        first_detail_for(&home, "gate").await,
        "Chore · Not planned yet"
    );
}

#[tokio::test]
async fn a_meal_says_its_day_and_which_plan_it_is_in() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("plan_meals", json!({"title": "Dinners for two", "meals": [{"day": "2026-12-06", "dish": "Pumpkin soup"}]})).await;

    assert_eq!(
        first_detail_for(&home, "pumpkin").await,
        "Meal · Sun 6 Dec · Dinners for two"
    );
}

#[tokio::test]
async fn a_note_says_who_it_came_from() {
    let home = TestHome::set_up().await;
    home.as_alex(
        "POST",
        "/api/notes",
        Some(json!({"transcript": "Let's swap bin nights", "summary": "Swap bin nights"})),
    )
    .await;

    assert_eq!(first_detail_for(&home, "swap").await, "Note · from Alex");
}
