mod support;

use serde_json::{Value, json};
use support::{TestHome, ToolAnswer};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

async fn agent_searches(home: &TestHome, arguments: Value) -> Value {
    agent(home, "search", arguments).await.json()
}

#[tokio::test]
async fn an_agent_can_search_with_a_typo() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "add_item",
        json!({"name": "Lemons", "place": "fridge"}),
    )
    .await;

    let found = agent_searches(&home, json!({"query": "lemmon"})).await;

    assert_eq!(
        (
            &found[0]["title"],
            &found[0]["kind"],
            &found[0]["closeness"]
        ),
        (&json!("Lemons"), &json!("item"), &json!("fuzzy"))
    );
}

#[tokio::test]
async fn an_agent_sees_lemons_are_already_on_the_list_before_adding_them_again() {
    let home = TestHome::set_up().await;
    agent(&home, "add_to_shopping_list", json!({"name": "lemon"})).await;

    let found = agent_searches(&home, json!({"query": "Lemons"})).await;

    assert_eq!(
        (&found[0]["kind"], &found[0]["closeness"]),
        (&json!("shopping"), &json!("exact"))
    );
}

#[tokio::test]
async fn an_agent_finds_food_by_another_name() {
    let home = TestHome::set_up().await;
    agent(
        &home,
        "add_item",
        json!({"name": "Red capsicum", "place": "fridge"}),
    )
    .await;

    let found = agent_searches(&home, json!({"query": "bell pepper"})).await;

    assert_eq!(found[0]["title"], json!("Red capsicum"));
}

#[tokio::test]
async fn an_agent_can_search_only_chores() {
    let home = TestHome::set_up().await;
    agent(&home, "add_chore", json!({"title": "Clean the fridge"})).await;
    agent(
        &home,
        "add_item",
        json!({"name": "Fridge magnets", "place": "house"}),
    )
    .await;

    let found = agent_searches(&home, json!({"query": "fridge", "kinds": ["chore"]})).await;

    assert_eq!(found.as_array().map(|results| results.len()), Some(1));
}

#[tokio::test]
async fn an_agent_is_told_to_type_something_when_the_search_is_blank() {
    let home = TestHome::set_up().await;

    let answer = agent(&home, "search", json!({"query": "  "})).await;

    assert!(answer.is_error && answer.text.contains("Type something"));
}
