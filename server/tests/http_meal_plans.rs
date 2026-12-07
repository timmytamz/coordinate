mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn the_dashboard_shows_the_weeks_menu_an_agent_planned() {
    let home = TestHome::set_up().await;
    home.plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;

    let plans = home.as_alex("GET", "/api/meal-plans", None).await;

    assert_eq!(
        plans.body[0]["meals"][0]["dish"],
        json!("Lemon salmon traybake")
    );
}

#[tokio::test]
async fn a_person_can_tick_a_dish_cooked_and_undo_it_from_the_dashboard() {
    let home = TestHome::set_up().await;
    home.stocks_the_kitchen().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![chicken_stir_fry()]))
        .await;
    let path = format!(
        "/api/meal-plans/{}/meals/{}/cooked",
        text_at(&plan, &["id"]),
        meal_id(&plan, "Chicken & spinach stir-fry")
    );

    let cooked = home.as_alex("POST", &path, None).await;
    let undone = home.as_alex("DELETE", &path, None).await;

    assert_eq!(
        (
            cooked.body["meals"][0]["cooked"].clone(),
            undone.body["meals"][0]["cooked"].clone()
        ),
        (json!(true), json!(false))
    );
}

#[tokio::test]
async fn a_person_can_change_a_price_from_the_dashboard() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;
    let path = format!(
        "/api/shopping/{}/price",
        text_at(&plan["to_buy"][0], &["id"])
    );

    let changed = home
        .as_alex("PUT", &path, Some(json!({"estimated_cost": 16.0})))
        .await;

    assert_eq!(changed.body["estimated_cost"], json!(16.0));
}

#[tokio::test]
async fn a_person_can_cancel_a_plan_from_the_dashboard() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(120.0, vec![salmon_traybake()]))
        .await;

    let cancelled = home
        .as_alex(
            "DELETE",
            &format!("/api/meal-plans/{}", text_at(&plan, &["id"])),
            None,
        )
        .await;

    assert_eq!(
        (
            cancelled.status,
            cancelled.body["change_ids"].as_array().map(Vec::len)
        ),
        (StatusCode::OK, Some(3))
    );
}
