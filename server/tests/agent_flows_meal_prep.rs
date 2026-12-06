mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_plan_the_week_using_whats_in_the_fridge_and_buy_only_the_rest() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry(), salmon_traybake()]))
        .await;

    assert_eq!(
        (
            ingredient_in(&plan, "Chicken & spinach stir-fry", "Chicken thighs")["status"].clone(),
            ingredient_in(&plan, "Chicken & spinach stir-fry", "Ginger")["status"].clone(),
            home.shopping_names().await,
        ),
        (
            json!("from_home"),
            json!("to_buy"),
            vec![
                "Ginger".to_string(),
                "Potatoes".to_string(),
                "Salmon fillets".to_string()
            ],
        )
    );
}

#[tokio::test]
async fn the_plan_adds_up_the_estimated_prices_against_the_budget() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry(), salmon_traybake()]))
        .await;

    assert_eq!(
        (
            plan["estimated_spend"].clone(),
            plan["budget_left"].clone(),
            plan["to_buy_count"].clone(),
            plan["from_home_count"].clone(),
        ),
        (json!(18.5), json!(101.5), json!(3), json!(3))
    );
}

#[tokio::test]
async fn an_agent_can_read_this_weeks_menu_day_by_day() {
    let home = TestHome::set_up().await;
    home.plans_the_week(week_of(120.0, vec![salmon_traybake(), chicken_stir_fry()]))
        .await;

    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        (
            plans[0]["meals"][0]["weekday"].clone(),
            plans[0]["meals"][0]["dish"].clone(),
            plans[0]["starts_on"].clone(),
            plans[0]["ends_on"].clone(),
        ),
        (
            json!("Mon"),
            json!("Chicken & spinach stir-fry"),
            json!(MONDAY),
            json!(TUESDAY)
        )
    );
}

#[tokio::test]
async fn cooking_a_dish_uses_up_only_its_share_from_the_inventory() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    home.alex_agent_uses(
        "mark_meal_cooked",
        json!({"plan_id": plan["id"], "meal_id": meal_id(&plan, "Chicken & spinach stir-fry")}),
    )
    .await;

    assert_eq!(
        (
            home.amount_in_inventory("Chicken thighs").await,
            home.amount_in_inventory("Spinach").await,
            home.amount_in_inventory("Rice").await,
        ),
        (json!(0.0), json!(1.0), json!(0.7))
    );
}

#[tokio::test]
async fn an_agent_can_undo_cooking_a_dish_and_get_the_food_back() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;
    let meal =
        json!({"plan_id": plan["id"], "meal_id": meal_id(&plan, "Chicken & spinach stir-fry")});
    home.alex_agent_uses("mark_meal_cooked", meal.clone()).await;

    home.alex_agent_uses("mark_meal_not_cooked", meal).await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        (
            home.amount_in_inventory("Chicken thighs").await,
            plans[0]["meals"][0]["cooked"].clone()
        ),
        (json!(500.0), json!(false))
    );
}

#[tokio::test]
async fn an_agent_can_cancel_a_plan_and_its_unbought_shopping_goes_too() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    home.alex_agent_uses("add_to_shopping_list", json!({"name": "Bin bags"}))
        .await;

    home.alex_agent_uses("cancel_meal_plan", json!({"plan_id": plan["id"]}))
        .await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        (plans, home.shopping_names().await),
        (json!([]), vec!["Bin bags".to_string()])
    );
}

#[tokio::test]
async fn an_agent_can_add_only_whats_missing_to_everyday_shopping() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;

    let answer = home
        .alex_agent_uses(
            "add_missing_to_shopping",
            json!({"needs": [needed("Milk", 1.0, "L"), needed("Bread", 1.0, ""), needed("Eggs", 6.0, "")]}),
        )
        .await
        .json();

    assert_eq!(
        (
            home.shopping_names().await,
            answer["already_at_home"][0]["name"].clone(),
            answer["already_at_home"][1]["name"].clone(),
        ),
        (vec!["Bread".to_string()], json!("Milk"), json!("Eggs"))
    );
}

#[tokio::test]
async fn an_agent_can_send_the_final_list_on_and_mark_where_it_went() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;

    let list = home
        .alex_agent_uses("shopping_list_to_send", json!({"meal_plan_id": plan["id"]}))
        .await
        .json();
    home.alex_agent_uses(
        "mark_shopping_sent",
        json!({"to": "Woolworths cart", "meal_plan_id": plan["id"]}),
    )
    .await;
    let shopping = home
        .alex_agent_uses("list_shopping", json!({}))
        .await
        .json();

    assert_eq!(
        (
            list["lines"].clone(),
            list["estimated_total"].clone(),
            shopping[0]["sent_to"].clone()
        ),
        (
            json!([
                "Potatoes, 600 g (about $3.00)",
                "Salmon fillets, 2 (about $14.00)"
            ]),
            json!(17.0),
            json!("Woolworths cart")
        )
    );
}

#[tokio::test]
async fn an_agent_can_keep_the_recipe_steps_with_a_dish() {
    let home = TestHome::set_up().await;
    let mut traybake = salmon_traybake();
    traybake["recipe"] = json!({"serves": 2, "steps": [
        {"text": "Heat the oven to 200°C"},
        {"text": "Roast the potatoes", "minutes": 20},
        {"text": "Add the salmon and roast", "minutes": 12}
    ]});

    let plan = home.plans_the_week(week_of(120.0, vec![traybake])).await;

    assert_eq!(
        (
            plan["meals"][0]["recipe"]["steps"][1]["minutes"].clone(),
            plan["meals"][0]["recipe"]["total_minutes"].clone(),
        ),
        (json!(20), json!(32))
    );
}
