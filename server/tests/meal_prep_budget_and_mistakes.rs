mod support;

use serde_json::{Value, json};
use support::*;

async fn planning_problem(home: &TestHome, plan: Value) -> String {
    let answer = home.alex_agent_uses("plan_meals", plan).await;
    assert!(answer.is_error, "expected a problem, got {}", answer.text);
    answer.text
}

#[tokio::test]
async fn going_over_budget_shows_how_much_over() {
    let home = TestHome::set_up().await;

    let plan = home
        .plans_the_week(week_of(10.0, vec![salmon_traybake()]))
        .await;

    assert_eq!(plan["budget_left"], json!(-7.0));
}

#[tokio::test]
async fn things_without_a_price_are_counted_but_never_guessed() {
    let home = TestHome::set_up().await;
    let tacos = dinner(
        MONDAY,
        "Tacos",
        vec![
            needed("Tortillas", 8.0, ""),
            needed_at_price("Lettuce", 1.0, "", 3.0),
        ],
    );

    let plan = home.plans_the_week(week_of(50.0, vec![tacos])).await;

    assert_eq!(
        (
            plan["estimated_spend"].clone(),
            plan["unpriced_count"].clone()
        ),
        (json!(3.0), json!(1))
    );
}

#[tokio::test]
async fn a_plan_without_a_budget_still_adds_up_the_prices() {
    let home = TestHome::set_up().await;

    let plan = home
        .plans_the_week(json!({"meals": [salmon_traybake()]}))
        .await;

    assert_eq!(
        (plan["estimated_spend"].clone(), plan["budget_left"].clone()),
        (json!(17.0), Value::Null)
    );
}

#[tokio::test]
async fn a_person_or_agent_can_give_their_own_price_later() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;

    home.alex_agent_uses(
        "set_shopping_price",
        json!({"entry_id": plan["to_buy"][0]["id"], "estimated_cost": 18.4}),
    )
    .await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(plans[0]["estimated_spend"], json!(21.4));
}

#[tokio::test]
async fn a_price_below_zero_is_refused() {
    let home = TestHome::set_up().await;
    let tacos = dinner(
        MONDAY,
        "Tacos",
        vec![needed_at_price("Lettuce", 1.0, "", -3.0)],
    );

    let problem = planning_problem(&home, week_of(50.0, vec![tacos])).await;

    assert!(problem.contains("price can't be below zero"), "{problem}");
}

#[tokio::test]
async fn a_plan_with_no_dishes_is_refused() {
    let home = TestHome::set_up().await;

    let problem = planning_problem(&home, week_of(50.0, vec![])).await;

    assert!(problem.contains("at least one dish"), "{problem}");
}

#[tokio::test]
async fn a_dish_without_a_name_is_refused() {
    let home = TestHome::set_up().await;

    let problem = planning_problem(&home, week_of(50.0, vec![dinner(MONDAY, " ", vec![])])).await;

    assert!(problem.contains("Give dish 1 a name"), "{problem}");
}

#[tokio::test]
async fn a_day_that_isnt_a_date_is_explained() {
    let home = TestHome::set_up().await;

    let problem = planning_problem(
        &home,
        week_of(50.0, vec![dinner("next Monday", "Tacos", vec![])]),
    )
    .await;

    assert!(problem.contains("YYYY-MM-DD"), "{problem}");
}

#[tokio::test]
async fn cooking_the_same_dish_twice_is_refused() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;
    let meal =
        json!({"plan_id": plan["id"], "meal_id": meal_id(&plan, "Chicken & spinach stir-fry")});
    home.alex_agent_uses("mark_meal_cooked", meal.clone()).await;

    let again = home.alex_agent_uses("mark_meal_cooked", meal).await;

    assert!(
        again.is_error && again.text.contains("already cooked"),
        "{}",
        again.text
    );
}

#[tokio::test]
async fn another_household_cannot_cook_your_plan() {
    let home = TestHome::set_up().await;
    let robin = Person::signs_up(&home.app, "Robin").await;
    let robins_household = robin.starts_household("Robin's flat").await;
    let robins_key = robin.new_agent_key(&robins_household.id).await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;

    let attempt = agent_uses(
        &home.app,
        &robins_key,
        "mark_meal_cooked",
        json!({"plan_id": plan["id"], "meal_id": meal_id(&plan, "Chicken & spinach stir-fry")}),
    )
    .await;

    assert!(attempt.is_error, "{}", attempt.text);
}

#[tokio::test]
async fn an_amount_below_zero_is_refused() {
    let home = TestHome::set_up().await;
    let odd = dinner(MONDAY, "Tacos", vec![needed("Lettuce", -2.0, "")]);

    let problem = planning_problem(&home, week_of(50.0, vec![odd])).await;

    assert!(problem.contains("amount can't be below zero"), "{problem}");
}

#[tokio::test]
async fn ticking_something_bought_twice_puts_it_away_only_once() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    let bought = json!({"entry_id": plan["to_buy"][0]["id"]});
    home.alex_agent_uses("mark_bought", bought.clone()).await;

    home.alex_agent_uses("mark_bought", bought).await;
    let items = home
        .alex_agent_uses("list_inventory", json!({}))
        .await
        .json();

    assert_eq!(items.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn cancelling_one_plan_keeps_shopping_another_plan_still_needs() {
    let home = TestHome::set_up().await;
    let first = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    let fish_pie = dinner(
        THURSDAY,
        "Fish pie",
        vec![needed("Salmon fillets", 2.0, "")],
    );
    home.plans_the_week(week_of(120.0, vec![fish_pie])).await;

    home.alex_agent_uses("cancel_meal_plan", json!({"plan_id": first["id"]}))
        .await;

    assert_eq!(
        home.shopping_names().await,
        vec!["Salmon fillets".to_string()]
    );
}

#[tokio::test]
async fn undoing_a_cooked_dish_puts_back_only_what_cooking_took() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;
    home.alex_agent_uses(
        "change_amount",
        json!({"name": "Chicken thighs", "change": -300}),
    )
    .await;
    let meal =
        json!({"plan_id": plan["id"], "meal_id": meal_id(&plan, "Chicken & spinach stir-fry")});
    home.alex_agent_uses("mark_meal_cooked", meal.clone()).await;

    home.alex_agent_uses("mark_meal_not_cooked", meal).await;

    assert_eq!(
        home.amount_in_inventory("Chicken thighs").await,
        json!(200.0)
    );
}
