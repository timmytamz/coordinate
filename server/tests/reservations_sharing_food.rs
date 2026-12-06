mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn a_lemon_saved_by_one_person_is_not_offered_to_another() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let found = shared.sam_checks("Lemon", 1.0).await;

    assert_eq!(found["status"], json!("missing"));
}

#[tokio::test]
async fn half_a_lemon_is_not_offered_when_the_whole_lemon_is_saved() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let found = shared.sam_checks("Lemon", 0.5).await;

    assert_eq!(found["status"], json!("missing"));
}

#[tokio::test]
async fn the_answer_says_who_saved_it_and_what_for() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let found = shared.sam_checks("Lemon", 0.5).await;

    assert_eq!(
        (
            found["saved_for"][0]["by"].clone(),
            found["saved_for"][0]["purpose"].clone(),
            found["saved_for"][0]["amount"].clone(),
        ),
        (json!("Alex"), json!(LEMON_TART), json!("1"))
    );
}

#[tokio::test]
async fn half_a_lemon_saved_leaves_the_other_half_for_someone_else() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 0.5, "dressing")).await;

    let found = shared.sam_checks("Lemon", 0.5).await;

    assert_eq!(found["status"], json!("at_home"));
}

#[tokio::test]
async fn needing_a_whole_lemon_when_half_is_saved_means_buying_one_lemon_not_half() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 0.5, "dressing")).await;

    let found = shared.sam_checks("Lemon", 1.0).await;

    assert_eq!(
        (found["status"].clone(), found["to_buy"].clone()),
        (json!("some_at_home"), json!("1"))
    );
}

#[tokio::test]
async fn adding_missing_things_to_shopping_buys_a_lemon_someone_else_saved() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    shared
        .sam_agent_uses(
            "add_missing_to_shopping",
            json!({"needs": [{"name": "Lemon", "quantity": 0.5}]}),
        )
        .await;

    assert_eq!(shared.home.shopping_names().await, vec!["Lemon"]);
}

#[tokio::test]
async fn saving_some_without_an_amount_tells_others_to_ask_first() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving_some("Lemon", "a drink")).await;

    let found = shared.sam_checks("Lemon", 0.5).await;

    assert_eq!(found["status"], json!("ask_first"));
}

#[tokio::test]
async fn a_person_asking_again_is_shown_their_own_saving() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let found = shared
        .home
        .alex_agent_uses(
            "check_what_we_have",
            json!({"needs": [{"name": "Lemon", "quantity": 1}]}),
        )
        .await
        .json();

    assert_eq!(found[0]["saved_for"][0]["is_yours"], json!(true));
}

#[tokio::test]
async fn food_saved_by_a_person_is_not_used_by_a_meal_plan() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let plan = shared
        .home
        .plans_the_week(week_of(
            50.0,
            vec![dinner(
                MONDAY,
                "Lemon chicken",
                vec![needed("Lemon", 1.0, "")],
            )],
        ))
        .await;

    assert_eq!(plan["to_buy"][0]["name"], json!("Lemon"));
}

#[tokio::test]
async fn food_a_meal_plan_saved_cannot_be_saved_again_by_a_person() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.home.stocks_the_kitchen().await;
    shared
        .home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    let answer = shared
        .sam_agent_uses(
            "reserve_item",
            json!({"name": "Chicken thighs", "quantity": 200, "unit": "g", "purpose": "lunch"}),
        )
        .await;

    assert!(answer.is_error && answer.text.contains("Chicken & spinach stir-fry"));
}

#[tokio::test]
async fn a_meal_plan_buys_food_someone_saved_without_an_amount() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving_some("Lemon", "a drink")).await;

    let plan = shared
        .home
        .plans_the_week(week_of(
            50.0,
            vec![dinner(
                MONDAY,
                "Lemon chicken",
                vec![needed("Lemon", 1.0, "")],
            )],
        ))
        .await;

    assert_eq!(plan["to_buy"][0]["name"], json!("Lemon"));
}

#[tokio::test]
async fn a_person_who_already_saved_some_is_asked_before_buying_more() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let outcome = shared
        .home
        .alex_agent_uses(
            "add_missing_to_shopping",
            json!({"needs": [{"name": "Lemon", "quantity": 1}]}),
        )
        .await
        .json();

    assert_eq!(
        (
            outcome["check_amount"][0]["status"].clone(),
            shared.home.shopping_names().await.len()
        ),
        (json!("saved_by_you"), 0)
    );
}

#[tokio::test]
async fn two_halves_needed_in_one_go_buy_one_lemon() {
    let shared = SharedHome::with_alex_and_sam().await;

    shared
        .sam_agent_uses(
            "add_missing_to_shopping",
            json!({"needs": [{"name": "Lemon", "quantity": 0.5}, {"name": "lemons", "quantity": 0.5}]}),
        )
        .await;

    assert_eq!(shared.home.shopping_names().await, vec!["Lemon"]);
}
