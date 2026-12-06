mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_plan_with_a_cost_also_goes_on_costs_paid_by_whoever_added_it() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/plans",
            Some(json!({"day": "2027-01-16", "title": "Surf lesson", "cost": 280})),
        )
        .await
        .body;

    assert_eq!(
        (
            trip["costs"][0]["what"].clone(),
            trip["costs"][0]["cents"].clone(),
            trip["spent_cents"].clone()
        ),
        (json!("Surf lesson"), json!(28_000), json!(28_000))
    );
}

#[tokio::test]
async fn costs_are_split_and_settled_up_between_everyone_on_the_trip() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let trip = home.alex_sees_trip(&trip_id).await;
    let priya_id = person_id(&trip, "Priya");
    let alex_id = person_id(&trip, "Alex");

    home.alex_on_trip(
        &trip_id,
        "POST",
        "/costs",
        Some(cost("Wategos cottage", 1200.0, &alex_id)),
    )
    .await;
    priya
        .adds("costs", cost("Dinner at The Farm", 180.0, &priya_id))
        .await;
    let trip = home.alex_sees_trip(&trip_id).await;

    assert_eq!(
        (trip["spent_cents"].clone(), trip["settle_up"].clone()),
        (
            json!(138_000),
            json!([{"from": priya_id, "to": alex_id, "cents": 51_000}])
        )
    );
}

#[tokio::test]
async fn marking_a_settle_up_payment_as_paid_leaves_nothing_owing() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let trip = home.alex_sees_trip(&trip_id).await;
    let (priya_id, alex_id) = (person_id(&trip, "Priya"), person_id(&trip, "Alex"));
    home.alex_on_trip(
        &trip_id,
        "POST",
        "/costs",
        Some(cost("Car hire", 240.0, &alex_id)),
    )
    .await;

    let trip = priya
        .adds(
            "payments",
            json!({"from": priya_id, "to": alex_id, "amount": 120}),
        )
        .await
        .body;

    assert_eq!(trip["settle_up"], json!([]));
}

#[tokio::test]
async fn a_cost_shared_by_nobody_on_the_trip_is_turned_away() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let reply = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/costs",
            Some(json!({"what": "Fuel", "amount": 60, "shared_by": ["someone-else"]})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_negative_cost_is_turned_away() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let reply = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/costs",
            Some(json!({"what": "Fuel", "amount": -5})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}
