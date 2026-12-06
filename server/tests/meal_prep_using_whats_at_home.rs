mod support;

use serde_json::{Value, json};
use support::*;

async fn check(home: &TestHome, need: Value) -> Value {
    home.alex_agent_uses("check_what_we_have", json!({"needs": [need]}))
        .await
        .json()[0]
        .clone()
}

#[tokio::test]
async fn names_match_whatever_the_capitals_or_plurals() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let found = check(&home, needed("egg", 3.0, "")).await;

    assert_eq!(found["status"], json!("at_home"));
}

#[tokio::test]
async fn kilograms_at_home_cover_grams_needed() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let found = check(&home, needed("Rice", 300.0, "g")).await;

    assert_eq!(found["status"], json!("at_home"));
}

#[tokio::test]
async fn part_at_home_means_buying_only_the_rest() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let found = check(&home, needed("Chicken thighs", 800.0, "g")).await;

    assert_eq!(
        (found["status"].clone(), found["to_buy"].clone()),
        (json!("some_at_home"), json!("300 g"))
    );
}

#[tokio::test]
async fn amounts_that_cant_be_compared_are_flagged_not_bought() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let found = check(&home, needed("Spinach", 200.0, "g")).await;

    assert_eq!(found["status"], json!("amount_unclear"));
}

#[tokio::test]
async fn something_not_at_home_is_missing() {
    let home = TestHome::set_up().await;

    let found = check(&home, needed("Feta", 200.0, "g")).await;

    assert_eq!(
        (found["status"].clone(), found["to_buy"].clone()),
        (json!("missing"), json!("200 g"))
    );
}

#[tokio::test]
async fn food_saved_for_one_plan_is_not_promised_to_the_next() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    home.plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    let found = check(&home, needed("Chicken thighs", 200.0, "g")).await;

    assert_eq!(found["status"], json!("missing"));
}

#[tokio::test]
async fn two_dishes_sharing_an_ingredient_each_get_their_own_share() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let pasta = dinner(
        THURSDAY,
        "Pumpkin & feta pasta",
        vec![needed("Spinach", 1.0, "bag")],
    );
    let curry = dinner(
        TUESDAY,
        "Spinach curry",
        vec![needed("Spinach", 1.0, "bag")],
    );
    let salad = dinner(MONDAY, "Big salad", vec![needed("Spinach", 1.0, "bag")]);

    let plan = home
        .plans_the_week(week_of(120.0, vec![salad, curry, pasta]))
        .await;

    assert_eq!(
        (
            ingredient_in(&plan, "Big salad", "Spinach")["status"].clone(),
            ingredient_in(&plan, "Spinach curry", "Spinach")["status"].clone(),
            ingredient_in(&plan, "Pumpkin & feta pasta", "Spinach")["status"].clone(),
        ),
        (json!("from_home"), json!("from_home"), json!("to_buy"))
    );
}

#[tokio::test]
async fn the_same_missing_ingredient_in_two_dishes_is_one_line_to_buy() {
    let home = TestHome::set_up().await;
    let monday = dinner(
        MONDAY,
        "Tacos",
        vec![needed_at_price("Lettuce", 1.0, "", 3.0)],
    );
    let tuesday = dinner(
        TUESDAY,
        "Burgers",
        vec![needed_at_price("Lettuce", 1.0, "", 3.0)],
    );

    let plan = home
        .plans_the_week(week_of(120.0, vec![monday, tuesday]))
        .await;

    assert_eq!(
        (
            home.shopping_names().await,
            plan["to_buy"][0]["amount"].clone(),
            plan["estimated_spend"].clone()
        ),
        (vec!["Lettuce".to_string()], json!("2"), json!(6.0))
    );
}

#[tokio::test]
async fn something_already_on_the_shopping_list_is_not_added_twice() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_to_shopping_list", json!({"name": "Potatoes"}))
        .await;

    home.plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;

    assert_eq!(
        home.shopping_names().await,
        vec!["Potatoes".to_string(), "Salmon fillets".to_string()]
    );
}

#[tokio::test]
async fn the_inventory_shows_what_is_saved_for_which_day() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    home.plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    let fridge = home
        .alex_agent_uses("list_inventory", json!({"place": "fridge"}))
        .await
        .json();

    let saved = &fridge[0]["saved_for"][0];
    assert_eq!(
        (
            saved["day"].clone(),
            saved["purpose"].clone(),
            saved["amount"].clone(),
            saved["by"].clone()
        ),
        (
            json!(MONDAY),
            json!("Chicken & spinach stir-fry"),
            json!("500 g"),
            json!("Alex")
        )
    );
}

#[tokio::test]
async fn using_saved_food_elsewhere_shows_the_dish_is_now_missing_it() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    home.plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    home.alex_agent_uses("remove_item", json!({"name": "Chicken thighs"}))
        .await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        ingredient_in(&plans[0], "Chicken & spinach stir-fry", "Chicken thighs")["status"],
        json!("missing_now")
    );
}

#[tokio::test]
async fn buying_something_for_a_dish_puts_it_in_the_inventory_saved_for_that_day() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    let entry_id = plan["to_buy"][0]["id"].clone();

    home.alex_agent_uses("mark_bought", json!({"entry_id": entry_id}))
        .await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        (
            home.amount_in_inventory("Salmon fillets").await,
            ingredient_in(&plans[0], "Lemon salmon traybake", "Salmon fillets")["status"].clone()
        ),
        (json!(2.0), json!("from_home"))
    );
}

#[tokio::test]
async fn what_a_meal_plan_needs_goes_in_the_meal_prep_section() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_to_shopping_list", json!({"name": "Bin bags"}))
        .await;

    home.plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    let meal_prep = home
        .alex_agent_uses("list_shopping", json!({"section": "meal_prep"}))
        .await
        .json();

    assert_eq!(meal_prep.as_array().map(|entries| entries.len()), Some(2));
}
