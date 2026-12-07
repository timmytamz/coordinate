mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_start_a_trip_and_plan_a_day() {
    let home = TestHome::set_up().await;

    let trip = home
        .alex_agent_uses("start_trip", byron_weekend())
        .await
        .json();
    let trip_id = text_at(&trip, &["id"]);
    let planned = home
        .alex_agent_uses("add_trip_plan", json!({"trip_id": trip_id, "day": "2027-01-15", "title": "Dinner at The Farm", "time": "19:00"}))
        .await
        .json();

    assert_eq!(
        (
            planned["days"][0]["plans"][0]["added_by"]["agent"].clone(),
            planned["days"][0]["plans"][0]["title"].clone()
        ),
        (json!(null), json!("Dinner at The Farm"))
    );
}

#[tokio::test]
async fn an_agent_can_list_the_households_trips() {
    let home = TestHome::set_up().await;
    home.alex_starts_byron().await;

    let trips = home.alex_agent_uses("list_trips", json!({})).await.json();

    assert_eq!(trips[0]["name"], json!(BYRON));
}

#[tokio::test]
async fn an_agent_can_add_a_cost_naming_who_paid() {
    let home = TestHome::set_up().await;
    let (trip_id, _priya) = home.byron_with_priya_as_guest().await;

    let trip = home
        .alex_agent_uses(
            "add_trip_cost",
            json!({"trip_id": trip_id, "what": "Car hire", "amount": 240, "paid_by": "priya"}),
        )
        .await
        .json();

    assert_eq!(
        trip["costs"][0]["paid_by"],
        json!(person_id(&trip, "Priya"))
    );
}

#[tokio::test]
async fn an_agent_can_pack_vote_and_remove() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let trip = home
        .alex_agent_uses(
            "add_trip_idea",
            json!({"trip_id": trip_id, "title": "Surf lesson"}),
        )
        .await
        .json();
    let idea_id = text_at(&trip["ideas"][0], &["id"]);
    home.alex_agent_uses(
        "vote_for_trip_idea",
        json!({"trip_id": trip_id, "idea_id": idea_id}),
    )
    .await;
    let packed = home
        .alex_agent_uses(
            "add_trip_packing",
            json!({"trip_id": trip_id, "name": "Esky"}),
        )
        .await
        .json();
    let esky_id = text_at(&packed["packing"][0], &["id"]);

    home.alex_agent_uses(
        "tick_trip_packing",
        json!({"trip_id": trip_id, "item_id": esky_id, "is_packed": true}),
    )
    .await;
    let trip = home
        .alex_agent_uses(
            "remove_from_trip",
            json!({"trip_id": trip_id, "list": "ideas", "entry_id": idea_id}),
        )
        .await;
    let after = home
        .alex_agent_uses("read_trip", json!({"trip_id": trip_id}))
        .await
        .json();

    assert_eq!(
        (
            trip.is_error,
            after["packed_count"].clone(),
            after["ideas"].clone()
        ),
        (false, json!(1), json!([]))
    );
}

#[tokio::test]
async fn an_agent_can_make_and_stop_the_invite_link() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;

    let link = home
        .alex_agent_uses("trip_invite_link", json!({"trip_id": trip_id}))
        .await
        .json();
    home.alex_agent_uses("stop_trip_invite_link", json!({"trip_id": trip_id}))
        .await;
    let join = home
        .guest_tries_to_join(&invite_token_in(&text_at(&link, &["link_path"])), "Sam")
        .await;

    assert_eq!(join.status, axum::http::StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_guests_own_ai_can_read_and_add_to_just_that_trip() {
    let home = TestHome::set_up().await;
    let (_trip_id, priya) = home.byron_with_priya_as_guest().await;

    priya
        .agent_uses("add_trip_idea", json!({"title": "Crystal Castle"}))
        .await;
    let trip = priya.agent_uses("read_trip", json!({})).await.json();

    assert_eq!(
        (trip["name"].clone(), trip["ideas"][0]["title"].clone()),
        (json!(BYRON), json!("Crystal Castle"))
    );
}

#[tokio::test]
async fn a_guests_ai_is_offered_only_trip_tools() {
    let home = TestHome::set_up().await;
    let (_trip_id, priya) = home.byron_with_priya_as_guest().await;

    let listed = Visit::new(&home.app)
        .send(
            "POST",
            &priya.agent_path,
            Some(rpc("tools/list", json!({}))),
        )
        .await;
    let names: Vec<String> = listed.body["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| text_at(tool, &["name"]))
        .collect();

    assert_eq!(
        (
            names.contains(&"read_trip".to_string()),
            names.contains(&"list_chores".to_string()),
            names.contains(&"delete_trip".to_string())
        ),
        (true, false, false)
    );
}

#[tokio::test]
async fn a_removed_guests_ai_is_locked_out() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let priya_id = person_id(&home.alex_sees_trip(&trip_id).await, "Priya");

    home.alex_agent_uses(
        "remove_trip_guest",
        json!({"trip_id": trip_id, "guest_id": priya_id}),
    )
    .await;
    let reply = Visit::new(&home.app)
        .send(
            "POST",
            &priya.agent_path,
            Some(call("read_trip", json!({}))),
        )
        .await;

    assert_eq!(reply.status, axum::http::StatusCode::UNAUTHORIZED);
}
