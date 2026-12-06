mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn starting_a_trip_puts_it_on_the_households_trip_list_with_a_countdown() {
    let home = TestHome::set_up().await;

    home.alex_starts_byron().await;
    let trips = home
        .alex
        .in_household(&home.household_id, "GET", "/api/trips", None)
        .await;

    assert_eq!(
        (
            trips.body[0]["name"].clone(),
            trips.body[0]["days_to_go"].clone()
        ),
        (json!(BYRON), json!(41))
    );
}

#[tokio::test]
async fn a_new_trip_has_one_day_card_for_each_day_from_start_to_end() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let trip = home.alex_sees_trip(&trip_id).await;

    assert_eq!(
        trip["days"]
            .as_array()
            .expect("days")
            .iter()
            .map(|day| day["day"].clone())
            .collect::<Vec<_>>(),
        vec![
            json!("2027-01-15"),
            json!("2027-01-16"),
            json!("2027-01-17"),
            json!("2027-01-18")
        ]
    );
}

#[tokio::test]
async fn a_trip_without_a_name_is_turned_away() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/trips",
            Some(json!({"name": "  ", "starts_on": "2027-01-15"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_trip_that_ends_before_it_starts_is_turned_away() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/trips",
            Some(json!({"name": "Hobart", "starts_on": "2027-01-15", "ends_on": "2027-01-10"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_plan_lands_on_its_day_in_time_order_showing_who_added_it() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    home.alex_on_trip(
        &trip_id,
        "POST",
        "/plans",
        Some(json!({"day": "2027-01-15", "time": "19:00", "title": "Dinner at The Farm"})),
    )
    .await;
    let trip = home
        .alex_on_trip(&trip_id, "POST", "/plans", Some(json!({"day": "2027-01-15", "time": "15:30", "title": "Check in", "is_booked": true})))
        .await
        .body;

    let friday = &trip["days"][0]["plans"];
    assert_eq!(
        (
            friday[0]["title"].clone(),
            friday[0]["is_booked"].clone(),
            friday[1]["title"].clone(),
            friday[1]["added_by"]["name"].clone()
        ),
        (
            json!("Check in"),
            json!(true),
            json!("Dinner at The Farm"),
            json!("Alex")
        )
    );
}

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

#[tokio::test]
async fn ideas_with_the_most_hearts_come_first_and_one_person_counts_once() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    home.alex_on_trip(
        &trip_id,
        "POST",
        "/ideas",
        Some(json!({"title": "Minyon Falls hike"})),
    )
    .await;
    let trip = priya
        .adds("ideas", json!({"title": "Surf lesson"}))
        .await
        .body;
    let surf_id = text_at(&trip["ideas"][1], &["id"]);

    home.alex_on_trip(
        &trip_id,
        "PUT",
        &format!("/ideas/{surf_id}/vote"),
        Some(json!({"is_voting": true})),
    )
    .await;
    let trip = home
        .alex_on_trip(
            &trip_id,
            "PUT",
            &format!("/ideas/{surf_id}/vote"),
            Some(json!({"is_voting": true})),
        )
        .await
        .body;

    assert_eq!(
        (
            trip["ideas"][0]["title"].clone(),
            trip["ideas"][0]["votes"].clone(),
            trip["ideas"][0]["has_my_vote"].clone()
        ),
        (json!("Surf lesson"), json!(1), json!(true))
    );
}

#[tokio::test]
async fn the_favourite_idea_can_go_straight_onto_a_day() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/ideas",
            Some(json!({"title": "Crystal Castle"})),
        )
        .await
        .body;
    let idea_id = text_at(&trip["ideas"][0], &["id"]);

    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            &format!("/ideas/{idea_id}/plan"),
            Some(json!({"day": "2027-01-16", "time": "14:00"})),
        )
        .await
        .body;

    assert_eq!(
        (
            trip["days"][1]["plans"][0]["title"].clone(),
            trip["ideas"].clone()
        ),
        (json!("Crystal Castle"), json!([]))
    );
}

#[tokio::test]
async fn packing_counts_what_is_packed() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    home.alex_on_trip(
        &trip_id,
        "POST",
        "/packing",
        Some(json!({"name": "Sunscreen"})),
    )
    .await;
    let trip = home
        .alex_on_trip(&trip_id, "POST", "/packing", Some(json!({"name": "Esky"})))
        .await
        .body;
    let esky_id = text_at(&trip["packing"][1], &["id"]);

    let trip = home
        .alex_on_trip(
            &trip_id,
            "PUT",
            &format!("/packing/{esky_id}"),
            Some(json!({"is_packed": true})),
        )
        .await
        .body;

    assert_eq!(
        (
            trip["packed_count"].clone(),
            trip["packing"][1]["is_packed"].clone()
        ),
        (json!(1), json!(true))
    );
}

#[tokio::test]
async fn removing_something_hands_it_back_so_undo_can_put_it_back() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/ideas",
            Some(json!({"title": "Crystal Castle"})),
        )
        .await
        .body;
    let idea_id = text_at(&trip["ideas"][0], &["id"]);

    let removed = home
        .alex_on_trip(&trip_id, "DELETE", &format!("/ideas/{idea_id}"), None)
        .await
        .body;
    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/put-back",
            Some(json!({"entry": removed["removed"]})),
        )
        .await
        .body;

    assert_eq!(trip["ideas"][0]["id"], json!(idea_id));
}

#[tokio::test]
async fn another_household_cannot_open_your_trip() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    let sams_home = sam.starts_household("Sam's flat").await;

    let reply = sam
        .in_household(&sams_home.id, "GET", &format!("/api/trips/{trip_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn deleting_a_trip_takes_it_off_the_list() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    home.alex_on_trip(&trip_id, "DELETE", "", None).await;
    let trips = home
        .alex
        .in_household(&home.household_id, "GET", "/api/trips", None)
        .await;

    assert_eq!(trips.body, json!([]));
}
