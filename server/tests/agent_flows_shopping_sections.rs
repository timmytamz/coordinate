mod support;

use serde_json::{Value, json};
use support::{TestHome, ToolAnswer};

async fn agent(home: &TestHome, tool: &str, arguments: Value) -> ToolAnswer {
    home.alex_agent_uses(tool, arguments).await
}

fn names(list: &ToolAnswer) -> Vec<String> {
    list.json()
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[tokio::test]
async fn an_agent_can_put_meal_prep_shopping_in_its_own_section() {
    let home = TestHome::set_up().await;

    let salmon = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Salmon fillets", "section": "meal_prep"}),
    )
    .await;
    agent(&home, "add_to_shopping_list", json!({"name": "Bin bags"})).await;
    let meal_prep = agent(&home, "list_shopping", json!({"section": "meal_prep"})).await;
    let everyday = agent(&home, "list_shopping", json!({"section": "everyday"})).await;
    let everything = agent(&home, "list_shopping", json!({})).await;

    assert_eq!(salmon.json()["section"], json!("meal_prep"));
    assert_eq!(names(&meal_prep), vec!["Salmon fillets"]);
    assert_eq!(names(&everyday), vec!["Bin bags"]);
    assert_eq!(names(&everything).len(), 2);
}

#[tokio::test]
async fn shopping_added_without_a_section_is_everyday() {
    let home = TestHome::set_up().await;

    let entry = agent(&home, "add_to_shopping_list", json!({"name": "Coffee"})).await;

    assert_eq!(entry.json()["section"], json!("everyday"));
}

#[tokio::test]
async fn an_unknown_section_is_refused_with_the_choices() {
    let home = TestHome::set_up().await;

    let answer = agent(
        &home,
        "add_to_shopping_list",
        json!({"name": "Coffee", "section": "snacks"}),
    )
    .await;

    assert!(answer.is_error);
    assert!(answer.text.contains("everyday"), "{}", answer.text);
}
