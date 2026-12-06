mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn a_friend_sees_who_invited_them_before_joining() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let token = home.alex_invites_friends(&trip_id).await;

    let preview = Visit::new(&home.app)
        .send("GET", &format!("/api/trip-invites/{token}"), None)
        .await;

    assert_eq!(
        (
            preview.body["trip_name"].clone(),
            preview.body["invited_by"].clone(),
            preview.body["first_names"].clone()
        ),
        (json!(BYRON), json!("Alex"), json!(["Alex"]))
    );
}

#[tokio::test]
async fn a_friend_joins_with_just_a_name_and_shows_up_as_a_guest() {
    let home = TestHome::set_up().await;
    let (trip_id, _priya) = home.byron_with_priya_as_guest().await;

    let trip = home.alex_sees_trip(&trip_id).await;

    assert_eq!(
        (
            names_of_people(&trip),
            trip["people"][1]["is_guest"].clone()
        ),
        (vec!["Alex".to_string(), "Priya".to_string()], json!(true))
    );
}

#[tokio::test]
async fn the_guest_pass_is_a_private_cookie_kept_out_of_the_address() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let token = home.alex_invites_friends(&trip_id).await;

    let reply = home.guest_tries_to_join(&token, "Priya").await;
    let cookie = reply.set_cookie.expect("cookie");

    assert_eq!(
        (
            cookie.contains("HttpOnly"),
            cookie.contains("SameSite=Strict"),
            reply.text.contains(&token)
        ),
        (true, true, false)
    );
}

#[tokio::test]
async fn a_guest_can_plan_on_the_trip() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    priya
        .adds(
            "plans",
            json!({"day": "2027-01-16", "title": "Lighthouse sunrise walk", "time": "06:00"}),
        )
        .await;
    let trip = home.alex_sees_trip(&trip_id).await;

    assert_eq!(
        (
            trip["days"][1]["plans"][0]["title"].clone(),
            trip["days"][1]["plans"][0]["added_by"]["name"].clone()
        ),
        (json!("Lighthouse sunrise walk"), json!("Priya"))
    );
}

#[tokio::test]
async fn a_guest_sees_nothing_of_the_household() {
    let home = TestHome::set_up().await;
    let (_trip_id, priya) = home.byron_with_priya_as_guest().await;

    let chores = priya.send("GET", "/api/chores", None).await;
    let trips = priya.send("GET", "/api/trips", None).await;

    assert_eq!(
        (chores.status, trips.status),
        (StatusCode::UNAUTHORIZED, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn a_guest_trip_view_has_no_emails_or_invite_link() {
    let home = TestHome::set_up().await;
    let (_trip_id, priya) = home.byron_with_priya_as_guest().await;

    let trip = priya.sees_the_trip().await;

    assert_eq!(
        (
            trip.text.contains("@example.com"),
            trip.body["invite"].clone(),
            trip.body["you"]["is_guest"].clone()
        ),
        (false, json!(null), json!(true))
    );
}

#[tokio::test]
async fn a_guest_cannot_delete_the_trip_or_invite_others() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    let delete = priya
        .send("DELETE", &format!("/api/trips/{trip_id}"), None)
        .await;
    let invite = priya
        .send("POST", &format!("/api/trips/{trip_id}/invite"), None)
        .await;

    assert_eq!(
        (delete.status, invite.status),
        (StatusCode::FORBIDDEN, StatusCode::FORBIDDEN)
    );
}

#[tokio::test]
async fn a_guest_pass_for_one_trip_does_not_open_another() {
    let home = TestHome::set_up().await;
    let (_byron_id, priya) = home.byron_with_priya_as_guest().await;
    let hobart_id = home.alex_starts_byron().await;

    let reply = Visit::new(&home.app)
        .with_header("cookie", &priya.cookie.replace(&priya.trip_id, &hobart_id))
        .send("GET", &format!("/api/trips/{hobart_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_removed_guest_is_locked_out_at_once_but_their_costs_stay() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let priya_id = person_id(&home.alex_sees_trip(&trip_id).await, "Priya");
    priya.adds("costs", cost("Dinner", 180.0, &priya_id)).await;

    home.alex_on_trip(&trip_id, "DELETE", &format!("/guests/{priya_id}"), None)
        .await;
    let trip = home.alex_sees_trip(&trip_id).await;

    assert_eq!(
        (
            priya.sees_the_trip().await.status,
            trip["spent_cents"].clone(),
            trip["people"][1]["has_left"].clone()
        ),
        (StatusCode::UNAUTHORIZED, json!(18_000), json!(true))
    );
}

#[tokio::test]
async fn turning_off_the_link_stops_new_joins_but_keeps_guests_already_in() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let token = home.alex_invites_friends(&trip_id).await;
    let priya = home.guest_joins(&token, "Priya").await;

    home.alex_on_trip(&trip_id, "DELETE", "/invite", None).await;
    let sam = home.guest_tries_to_join(&token, "Sam").await;

    assert_eq!(
        (sam.status, priya.sees_the_trip().await.status),
        (StatusCode::NOT_FOUND, StatusCode::OK)
    );
}

#[tokio::test]
async fn a_made_up_invite_link_does_not_work() {
    let home = TestHome::set_up().await;

    let reply = home
        .guest_tries_to_join("0123456789abcdef0123456789abcdef", "Mallory")
        .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn joining_without_a_name_is_turned_away() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let token = home.alex_invites_friends(&trip_id).await;

    let reply = home.guest_tries_to_join(&token, "   ").await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_guest_who_leaves_can_no_longer_open_the_trip() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    priya
        .send("DELETE", &format!("/api/trips/{trip_id}/guest"), None)
        .await;

    assert_eq!(priya.sees_the_trip().await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_new_agent_address_stops_the_old_one() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;

    let fresh = priya
        .send(
            "POST",
            &format!("/api/trips/{trip_id}/guest/new-address"),
            None,
        )
        .await;
    let old_address = priya.agent_uses("read_trip", json!({})).await;

    assert_eq!(
        (
            fresh.status,
            old_address.is_error || old_address.text.is_empty()
        ),
        (StatusCode::OK, true)
    );
}
