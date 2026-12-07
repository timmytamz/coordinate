mod support;

use serde_json::{Value, json};
use support::*;

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

#[tokio::test]
async fn shopping_added_without_an_amount_is_one() {
    let home = TestHome::set_up().await;

    let entry = agent(&home, "add_to_shopping_list", json!({"name": "Coffee"})).await;

    assert_eq!(entry.json()["quantity"], json!(1.0));
}

#[tokio::test]
async fn shopping_without_a_unit_says_so_with_an_empty_unit() {
    let home = TestHome::set_up().await;

    let entry = agent(&home, "add_to_shopping_list", json!({"name": "Spoon"})).await;

    assert_eq!(entry.json()["unit"], json!(""));
}

#[tokio::test]
async fn shopping_keeps_the_amount_and_unit_an_agent_gives() {
    let home = TestHome::set_up().await;

    let entry = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Milk", "quantity": 2, "unit": " L "}),
    )
    .await
    .json();

    assert_eq!(
        (entry["quantity"].clone(), entry["unit"].clone()),
        (json!(2.0), json!("L"))
    );
}

#[tokio::test]
async fn shopping_for_zero_or_less_is_refused_in_plain_words() {
    let home = TestHome::set_up().await;

    let none = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Milk", "quantity": 0}),
    )
    .await;
    let below = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Milk", "quantity": -1}),
    )
    .await;

    assert!(
        none.is_error && none.text.contains("above 0"),
        "{}",
        none.text
    );
    assert!(
        below.is_error && below.text.contains("above 0"),
        "{}",
        below.text
    );
}

#[tokio::test]
async fn inventory_added_with_zero_is_refused() {
    let home = TestHome::set_up().await;

    let answer = agent(
        &home,
        "add_item",
        json!({"name": "Milk", "place": "fridge", "quantity": 0}),
    )
    .await;

    assert!(
        answer.is_error && answer.text.contains("above 0"),
        "{}",
        answer.text
    );
}

#[tokio::test]
async fn saving_food_without_an_amount_is_refused_and_says_what_is_free() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared
        .has(json!({"name": "Rice", "place": "pantry", "quantity": 500, "unit": "g"}))
        .await;

    let answer = shared
        .alex_saves(json!({"name": "Rice", "purpose": "fried rice"}))
        .await;

    assert!(answer.is_error, "{}", answer.text);
    assert!(answer.text.contains("500 g"), "{}", answer.text);
}

#[tokio::test]
async fn saving_food_in_a_unit_that_cannot_be_compared_is_refused() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared
        .has(json!({"name": "Rice", "place": "pantry", "quantity": 500, "unit": "g"}))
        .await;

    let answer = shared
        .alex_saves(json!({"name": "Rice", "quantity": 2, "unit": "cups", "purpose": "fried rice"}))
        .await;

    assert!(
        answer.is_error && answer.text.contains(" g"),
        "{}",
        answer.text
    );
}

#[tokio::test]
async fn a_recipe_line_without_an_amount_goes_on_the_list_as_one() {
    let home = TestHome::set_up().await;

    agent(
        &home,
        "add_missing_to_shopping",
        json!({"needs": [{"name": "Basil"}]}),
    )
    .await;
    let list = agent(&home, "list_shopping", json!({})).await.json();

    assert_eq!(
        (list[0]["name"].clone(), list[0]["quantity"].clone()),
        (json!("Basil"), json!(1.0))
    );
}
