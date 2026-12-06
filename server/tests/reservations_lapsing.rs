use chrono::NaiveDate;
use coordinate::inventory::model::{Item, Place};
use coordinate::meal_plans::model::{Ingredient, Meal, MealPlan, SavedFromHome};
use coordinate::reservations::claims::active_claims;
use coordinate::reservations::model::Reservation;

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("day")
}

fn lemon_saved_until(needed_by: Option<&str>) -> Item {
    Item {
        id: "lemon".into(),
        name: "Lemon".into(),
        place: Place::Fridge,
        quantity: 1.0,
        unit: String::new(),
        use_by: None,
        low_at: None,
        added_by: "alex".into(),
        reservations: vec![Reservation {
            id: "saving".into(),
            member_id: "sam".into(),
            purpose: "lemon tart".into(),
            quantity: Some(1.0),
            needed_by: needed_by.map(day),
            reserved_at: day("2026-12-01").and_hms_opt(9, 0, 0).expect("time"),
        }],
    }
}

fn lemon_chicken_on(meal_day: &str) -> MealPlan {
    MealPlan {
        id: "plan".into(),
        title: "Dinners".into(),
        budget: None,
        planned_by: "alex".into(),
        meals: vec![Meal {
            id: "meal".into(),
            day: day(meal_day),
            dish: "Lemon chicken".into(),
            recipe: None,
            cooked_at: None,
            ingredients: vec![Ingredient {
                name: "Lemon".into(),
                quantity: Some(1.0),
                unit: String::new(),
                place: Place::Fridge,
                saved: vec![SavedFromHome::new("lemon".into(), Some(1.0))],
                to_buy: None,
                is_amount_unclear: false,
            }],
        }],
    }
}

#[test]
fn a_saving_still_holds_on_the_day_it_is_needed() {
    let items = [lemon_saved_until(Some("2026-12-05"))];

    let claims = active_claims(&items, &[], day("2026-12-05"));

    assert_eq!(claims.len(), 1);
}

#[test]
fn a_saving_lets_go_the_day_after_it_was_needed() {
    let items = [lemon_saved_until(Some("2026-12-05"))];

    let claims = active_claims(&items, &[], day("2026-12-06"));

    assert!(claims.is_empty());
}

#[test]
fn a_saving_with_no_day_holds_until_it_is_used_or_freed() {
    let items = [lemon_saved_until(None)];

    let claims = active_claims(&items, &[], day("2027-03-01"));

    assert_eq!(claims.len(), 1);
}

#[test]
fn a_dish_from_a_past_day_that_was_never_cooked_stops_holding_food() {
    let items = [lemon_saved_until(None)];

    let claims = active_claims(&items, &[lemon_chicken_on("2026-12-04")], day("2026-12-05"));

    assert_eq!(claims.len(), 1);
}

#[test]
fn a_listed_saving_says_when_its_day_has_passed() {
    let lemon = lemon_saved_until(Some("2026-12-05"));

    assert!(coordinate::reservations::claims::has_lapsed(
        &lemon.reservations[0].needed_by,
        day("2026-12-06")
    ));
}
