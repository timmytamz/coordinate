mod support;

use serde_json::{Value, json};
use support::{TestHome, ToolAnswer};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

async fn add(home: &TestHome, name: &str) -> Value {
    agent(home, "add_to_shopping_list", json!({ "name": name }))
        .await
        .json()
}

fn names(list: &Value) -> Vec<String> {
    list.as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[tokio::test]
async fn something_added_lands_in_its_aisle_on_its_own() {
    let home = TestHome::set_up().await;

    let bread = add(&home, "Sourdough bread").await;

    assert_eq!(bread["aisle"], json!("bakery"));
}

#[tokio::test]
async fn an_agent_can_say_which_aisle_when_adding() {
    let home = TestHome::set_up().await;

    let candles = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Birthday candles", "aisle": "baking_and_party"}),
    )
    .await;
    let picked = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Birthday candles", "aisle": "pantry"}),
    )
    .await;

    assert!(candles.is_error);
    assert!(candles.text.contains("fruit_veg"), "{}", candles.text);
    assert_eq!(picked.json()["aisle"], json!("pantry"));
}

#[tokio::test]
async fn the_list_comes_in_the_order_you_walk_the_shop() {
    let home = TestHome::set_up().await;
    for name in [
        "Frozen peas",
        "Milk",
        "Bin bags",
        "Bananas",
        "Bread",
        "Apples",
    ] {
        add(&home, name).await;
    }

    let list = agent(&home, "list_shopping", json!({})).await.json();

    assert_eq!(
        names(&list),
        [
            "Bananas",
            "Apples",
            "Bread",
            "Bin bags",
            "Milk",
            "Frozen peas"
        ]
    );
}

#[tokio::test]
async fn an_agent_can_ask_for_the_list_grouped_by_aisle() {
    let home = TestHome::set_up().await;
    for name in ["Milk", "Bananas", "Apples"] {
        add(&home, name).await;
    }

    let grouped = agent(&home, "list_shopping", json!({"by_aisle": true}))
        .await
        .json();

    assert_eq!(grouped["aisles"][0]["aisle"], json!("fruit_veg"));
    assert_eq!(grouped["aisles"][0]["name"], json!("Fruit & veg"));
    assert_eq!(
        names(&grouped["aisles"][0]["entries"]),
        ["Bananas", "Apples"]
    );
    assert_eq!(grouped["aisles"][1]["name"], json!("Dairy & eggs"));
    assert_eq!(grouped["aisles"].as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn an_agent_can_move_something_to_another_aisle() {
    let home = TestHome::set_up().await;
    let vegemite = add(&home, "Mystery spread").await;

    let moved = agent(
        &home,
        "set_shopping_aisle",
        json!({"entry_id": vegemite["id"], "aisle": "breakfast"}),
    )
    .await;

    assert_eq!(moved.json()["aisle"], json!("breakfast"));
}

#[tokio::test]
async fn a_moved_food_goes_straight_to_that_aisle_next_time_even_as_a_plural() {
    let home = TestHome::set_up().await;
    let first = add(&home, "Mystery spread").await;
    agent(
        &home,
        "set_shopping_aisle",
        json!({"entry_id": first["id"], "aisle": "breakfast"}),
    )
    .await;
    agent(&home, "mark_bought", json!({"entry_id": first["id"]})).await;

    let again = add(&home, "Mystery spreads").await;

    assert_eq!(again["aisle"], json!("breakfast"));
}

#[tokio::test]
async fn moving_something_that_is_not_on_the_list_says_so() {
    let home = TestHome::set_up().await;

    let answer = agent(
        &home,
        "set_shopping_aisle",
        json!({"entry_id": "no-such-entry", "aisle": "bakery"}),
    )
    .await;

    assert!(answer.is_error);
}

#[tokio::test]
async fn the_list_to_send_on_is_in_aisle_order_with_aisle_headings() {
    let home = TestHome::set_up().await;
    for name in ["Milk", "Bananas"] {
        add(&home, name).await;
    }

    let to_send = agent(&home, "shopping_list_to_send", json!({}))
        .await
        .json();

    assert_eq!(to_send["lines"], json!(["Bananas, 1", "Milk, 1"]));
    assert_eq!(
        to_send["text"],
        json!("Fruit & veg\nBananas, 1\n\nDairy & eggs\nMilk, 1")
    );
}
