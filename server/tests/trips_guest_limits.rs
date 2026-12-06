mod support;

use axum::http::StatusCode;
use support::*;

const MOST_GUESTS: usize = 20;

#[tokio::test]
async fn a_guest_who_left_frees_their_place_on_a_full_trip() {
    let home = TestHome::set_up().await;
    let (trip_id, priya) = home.byron_with_priya_as_guest().await;
    let token = home.alex_invites_friends(&trip_id).await;
    home.friends_join(&token, MOST_GUESTS - 1).await;
    priya
        .send("DELETE", &format!("/api/trips/{trip_id}/guest"), None)
        .await;

    let reply = home
        .friend_tries_to_join_from(&token, "Sam", "198.51.100.7")
        .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
}

#[tokio::test]
async fn a_full_trip_turns_the_next_friend_away() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let token = home.alex_invites_friends(&trip_id).await;
    home.friends_join(&token, MOST_GUESTS).await;

    let reply = home
        .friend_tries_to_join_from(&token, "Sam", "198.51.100.7")
        .await;

    assert_eq!(
        reply.status,
        StatusCode::CONFLICT,
        "{}",
        reply.text
    );
}

#[tokio::test]
async fn taking_something_off_the_packing_list_removes_it() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    let trip = home
        .alex_on_trip(
            &trip_id,
            "POST",
            "/packing",
            Some(serde_json::json!({"name": "Sunscreen"})),
        )
        .await
        .body;
    let item_id = text_at(&trip["packing"][0], &["id"]);

    let reply = home
        .alex_on_trip(&trip_id, "DELETE", &format!("/packing/{item_id}"), None)
        .await;

    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
}
