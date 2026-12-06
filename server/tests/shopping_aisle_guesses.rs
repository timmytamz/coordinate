use coordinate::shopping::aisles::{Aisle, guess_aisle};

#[test]
fn bananas_are_in_fruit_and_veg_whatever_the_capitals() {
    assert_eq!(guess_aisle("BANANAS"), Aisle::FruitVeg);
}

#[test]
fn baby_spinach_is_fruit_and_veg_not_the_baby_aisle() {
    assert_eq!(guess_aisle("Baby spinach"), Aisle::FruitVeg);
}

#[test]
fn peanut_butter_is_with_the_spreads_not_the_dairy() {
    assert_eq!(guess_aisle("Peanut butter"), Aisle::Breakfast);
}

#[test]
fn coconut_milk_is_in_the_pantry_not_the_dairy() {
    assert_eq!(guess_aisle("Coconut milk"), Aisle::Pantry);
}

#[test]
fn frozen_peas_are_in_the_freezer_not_with_the_fresh_peas() {
    assert_eq!(guess_aisle("Frozen peas"), Aisle::Frozen);
}

#[test]
fn ice_cream_is_frozen() {
    assert_eq!(guess_aisle("Ice cream"), Aisle::Frozen);
}

#[test]
fn a_pineapple_is_not_mistaken_for_an_apple_by_spelling() {
    assert_eq!(guess_aisle("Pineapple juice"), Aisle::Drinks);
}

#[test]
fn australian_names_find_their_aisles() {
    let guesses = [
        guess_aisle("Capsicum"),
        guess_aisle("Weet-Bix"),
        guess_aisle("Vegemite"),
        guess_aisle("Tim Tams"),
        guess_aisle("Dishwasher tablets"),
        guess_aisle("Snags"),
    ];

    assert_eq!(
        guesses,
        [
            Aisle::FruitVeg,
            Aisle::Breakfast,
            Aisle::Breakfast,
            Aisle::Snacks,
            Aisle::Cleaning,
            Aisle::MeatSeafood,
        ]
    );
}

#[test]
fn something_coordinate_cannot_place_goes_in_other() {
    assert_eq!(guess_aisle("Thing for Mum"), Aisle::Other);
}

#[test]
fn a_blank_name_goes_in_other() {
    assert_eq!(guess_aisle("   "), Aisle::Other);
}

#[test]
fn aisles_follow_an_australian_supermarket_walk_fresh_first_cold_last() {
    let walk: Vec<&str> = Aisle::IN_STORE_ORDER
        .iter()
        .map(|aisle| aisle.name())
        .collect();

    assert_eq!(
        walk,
        [
            "Fruit & veg",
            "Bakery",
            "Deli",
            "Meat & seafood",
            "Pantry",
            "Breakfast & spreads",
            "Snacks & sweets",
            "Drinks",
            "Health & beauty",
            "Baby",
            "Cleaning & household",
            "Pets",
            "Dairy & eggs",
            "Frozen",
            "Other",
        ]
    );
}
