mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn the_inventory_shows_who_saved_what_and_how_much_is_free() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(3.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let lemon = shared.item_named("Lemon").await;

    assert_eq!(
        (
            lemon["free"].clone(),
            lemon["saved_for"][0]["by"].clone(),
            lemon["saved_for"][0]["purpose"].clone(),
        ),
        (json!(2.0), json!("Alex"), json!(LEMON_TART))
    );
}

#[tokio::test]
async fn names_match_whatever_the_capitals_or_plurals() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(2.0)).await;

    let answer = shared.alex_saves(saving("lemons", 1.0, LEMON_TART)).await;

    assert_eq!(answer.json()["saving"]["name"], json!("Lemon"));
}

#[tokio::test]
async fn grams_saved_come_off_kilograms_at_home() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.home.stocks_the_kitchen().await;

    shared
        .alex_saves(json!({"name": "Rice", "quantity": 300, "unit": "g", "purpose": "sushi"}))
        .await;

    assert_eq!(shared.item_named("Rice").await["free"], json!(0.7));
}

#[tokio::test]
async fn saving_more_than_is_free_saves_what_is_left_and_says_how_much_to_buy() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(2.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let answer = shared
        .sam_agent_uses("reserve_item", saving("Lemon", 3.0, "lemonade"))
        .await
        .json();

    assert_eq!(
        (
            answer["saving"]["amount"].clone(),
            answer["short_by"].clone()
        ),
        (json!("1"), json!("2"))
    );
}

#[tokio::test]
async fn saving_when_nothing_is_free_is_refused_and_names_who_has_it() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let answer = shared
        .sam_agent_uses("reserve_item", saving("Lemon", 0.5, "tea"))
        .await;

    assert!(answer.is_error && answer.text.contains("Alex") && answer.text.contains(LEMON_TART));
}

#[tokio::test]
async fn saving_for_a_day_that_has_passed_is_refused() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;

    let answer = shared
        .alex_saves(
            json!({"name": "Lemon", "quantity": 1, "purpose": "tart", "needed_by": "2026-12-01"}),
        )
        .await;

    assert!(answer.is_error);
}

#[tokio::test]
async fn an_agent_can_save_food_for_another_person() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;

    shared
        .alex_saves(json!({"name": "Lemon", "quantity": 1, "purpose": "tea", "for_person": "Sam"}))
        .await;

    assert_eq!(
        shared.item_named("Lemon").await["saved_for"][0]["by"],
        json!("Sam")
    );
}

#[tokio::test]
async fn using_a_saving_takes_that_much_out_of_the_inventory() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(3.0)).await;
    let saved = shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    shared
        .home
        .alex_agent_uses(
            "use_reservation",
            json!({"reservation_id": saved.field(&["saving", "id"])}),
        )
        .await;
    let lemon = shared.item_named("Lemon").await;

    assert_eq!(
        (
            lemon["quantity"].clone(),
            lemon["free"].clone(),
            lemon.get("saved_for").cloned()
        ),
        (json!(2.0), json!(2.0), None)
    );
}

#[tokio::test]
async fn using_part_of_a_saving_keeps_the_rest_saved() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(3.0)).await;
    let saved = shared.alex_saves(saving("Lemon", 2.0, LEMON_TART)).await;

    shared
        .home
        .alex_agent_uses(
            "use_reservation",
            json!({"reservation_id": saved.field(&["saving", "id"]), "quantity": 1}),
        )
        .await;
    let lemon = shared.item_named("Lemon").await;

    assert_eq!(
        (
            lemon["quantity"].clone(),
            lemon["saved_for"][0]["amount"].clone()
        ),
        (json!(2.0), json!("1"))
    );
}

#[tokio::test]
async fn freeing_a_saving_lets_others_use_it_again() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    let saved = shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    shared
        .sam_agent_uses(
            "release_reservation",
            json!({"reservation_id": saved.field(&["saving", "id"])}),
        )
        .await;

    assert_eq!(
        shared.sam_checks("Lemon", 1.0).await["status"],
        json!("at_home")
    );
}

#[tokio::test]
async fn using_saved_food_without_the_saving_shows_too_much_is_saved() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    shared
        .sam_agent_uses("change_amount", json!({"name": "Lemon", "change": -1}))
        .await;

    assert_eq!(
        shared.item_named("Lemon").await["is_over_saved"],
        json!(true)
    );
}

#[tokio::test]
async fn an_agent_can_list_every_saving_in_the_home() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(2.0)).await;
    shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;

    let savings = shared
        .sam_agent_uses("list_reservations", json!({}))
        .await
        .json();

    assert_eq!(
        (savings[0]["name"].clone(), savings[0]["by"].clone()),
        (json!("Lemon"), json!("Alex"))
    );
}

#[tokio::test]
async fn food_saved_without_an_amount_shows_nothing_free() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;
    shared.alex_saves(saving_some("Lemon", "a drink")).await;

    assert_eq!(shared.item_named("Lemon").await["free"], json!(0.0));
}

#[tokio::test]
async fn using_a_saving_without_an_amount_ends_it_and_leaves_the_count_alone() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(2.0)).await;
    let saved = shared.alex_saves(saving_some("Lemon", "a drink")).await;

    let answer = shared
        .home
        .alex_agent_uses(
            "use_reservation",
            json!({"reservation_id": saved.field(&["saving", "id"])}),
        )
        .await;
    let lemon = shared.item_named("Lemon").await;

    assert_eq!(
        (
            answer.is_error,
            lemon["quantity"].clone(),
            lemon.get("saved_for").cloned()
        ),
        (false, json!(2.0), None)
    );
}
