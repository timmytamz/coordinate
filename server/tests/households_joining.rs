mod support;

use axum::http::StatusCode;
use chrono::Duration;
use serde_json::json;
use support::*;

const LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const WRONG_CODE: &str = "ABCD-EFGH-2345";
const OLD_EIGHT_DIGIT_CODE: &str = "4821 7739";

#[tokio::test]
async fn starting_a_household_makes_you_its_owner_and_gives_a_twelve_character_join_code() {
    let app = fresh_app().await;
    let alex = Person::signs_up(&app, "Alex").await;

    let household = alex.starts_household("Our place").await;
    let me = alex
        .in_household(&household.id, "GET", "/api/members/me", None)
        .await;
    let code_as_typed = household.join_code.replace('-', "");

    assert_eq!(
        (
            code_as_typed.len(),
            code_as_typed
                .chars()
                .all(|character| LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE.contains(character)),
            me.body["role"].clone()
        ),
        (12, true, json!("owner"))
    );
}

#[tokio::test]
async fn someone_with_the_code_can_join_as_a_member() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let joined = sam.joins_with(&home.join_code).await;
    let me = sam
        .in_household(&home.household_id, "GET", "/api/members/me", None)
        .await;

    assert_eq!(
        (
            joined.status,
            joined.body["household"]["name"].clone(),
            me.body["role"].clone()
        ),
        (StatusCode::OK, json!("Our place"), json!("member"))
    );
}

#[tokio::test]
async fn capitals_spaces_and_dashes_in_a_typed_code_do_not_matter() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    let typed = format!(" {} ", home.join_code.replace('-', " ")).to_lowercase();

    let joined = sam.joins_with(&typed).await;

    assert_eq!(joined.status, StatusCode::OK);
}

#[tokio::test]
async fn a_wrong_code_does_not_open_any_household() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let reply = sam.joins_with(WRONG_CODE).await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::NOT_FOUND,
            json!(
                "That code doesn't open a household. It may be mistyped or more than 7 days old. Ask for a new one."
            )
        )
    );
}

#[tokio::test]
async fn a_join_code_stops_working_after_seven_days() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let app = app_with_clock(&clock).await;
    let alex = Person::signs_up(&app, "Alex").await;
    let household = alex.starts_household("Our place").await;
    let sam = Person::signs_up(&app, "Sam").await;

    clock.move_on(Duration::days(7) + Duration::minutes(1));
    let reply = sam.joins_with(&household.join_code).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ten_wrong_codes_in_an_hour_pause_joining_for_that_account() {
    let home = TestHome::set_up().await;
    let mallory = Person::signs_up(&home.app, "Mallory").await;
    mallory.guesses_wrong_codes(10).await;

    let with_the_right_code = mallory.joins_with(&home.join_code).await;

    assert_eq!(with_the_right_code.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn wrong_codes_from_many_accounts_on_one_network_are_paused_too() {
    let home = TestHome::set_up().await;
    for name in ["Ann", "Ben", "Cat", "Dan", "Eve"] {
        let guesser = Person::signs_up_from(&home.app, name, "198.51.100.9").await;
        guesser.guesses_wrong_codes(2).await;
    }
    let sixth = Person::signs_up_from(&home.app, "Fay", "198.51.100.10").await;
    let sixth_on_same_network = Visit::new(&home.app)
        .from("198.51.100.9")
        .with_session(&sixth.session)
        .send(
            "POST",
            "/api/households/join",
            Some(json!({"code": home.join_code})),
        )
        .await;

    assert_eq!(sixth_on_same_network.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn the_join_code_is_never_shown_again_after_it_is_made() {
    let home = TestHome::set_up().await;

    let account = home.alex.send("GET", "/api/account", None).await;
    let people = home
        .alex
        .in_household(&home.household_id, "GET", "/api/members", None)
        .await;

    assert!(!account.text.contains(&home.join_code) && !people.text.contains(&home.join_code));
}

#[tokio::test]
async fn a_new_join_code_stops_the_old_one_working() {
    let home = TestHome::set_up().await;
    let fresh = home
        .alex
        .in_household(&home.household_id, "POST", "/api/household/join-code", None)
        .await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let with_old = sam.joins_with(&home.join_code).await;
    let with_new = sam
        .joins_with(fresh.body["join_code"].as_str().expect("code"))
        .await;

    assert_eq!(
        (with_old.status, with_new.status),
        (StatusCode::NOT_FOUND, StatusCode::OK)
    );
}

#[tokio::test]
async fn only_owners_can_make_a_new_join_code() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;

    let reply = sam
        .in_household(&home.household_id, "POST", "/api/household/join-code", None)
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn joining_a_household_you_are_already_in_is_refused() {
    let home = TestHome::set_up().await;

    let reply = home.alex.joins_with(&home.join_code).await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_old_eight_digit_code_is_refused_with_its_own_message() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let reply = sam.joins_with(OLD_EIGHT_DIGIT_CODE).await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("Old 8-digit codes no longer work. Ask for a new join code or an invite link.")
        )
    );
}

#[tokio::test]
async fn a_code_of_the_wrong_length_is_refused_with_what_a_code_looks_like() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;

    let reply = sam.joins_with("ABCD-EFGH").await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("A join code is 12 letters and numbers, like ABCD-EFGH-2345")
        )
    );
}

#[tokio::test]
async fn old_eight_digit_codes_do_not_use_up_wrong_guesses() {
    let home = TestHome::set_up().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    for _ in 0..10 {
        sam.joins_with(OLD_EIGHT_DIGIT_CODE).await;
    }

    let with_the_right_code = sam.joins_with(&home.join_code).await;

    assert_eq!(with_the_right_code.status, StatusCode::OK);
}

#[tokio::test]
async fn a_thousand_wrong_codes_from_strangers_do_not_pause_joining_for_everyone_else() {
    let home = TestHome::set_up().await;
    for stranger in 0..100 {
        let network = format!("203.0.113.{stranger}");
        Person::signs_up_from(&home.app, &format!("Stranger {stranger}"), &network)
            .await
            .guesses_wrong_codes(10)
            .await;
    }
    let sam = Person::signs_up(&home.app, "Sam").await;

    let with_the_right_code = sam.joins_with(&home.join_code).await;

    assert_eq!(with_the_right_code.status, StatusCode::OK);
}

#[tokio::test]
async fn a_join_code_is_shown_in_three_groups_of_four_so_it_is_easy_to_read_out() {
    let home = TestHome::set_up().await;

    let group_lengths: Vec<usize> = home.join_code.split('-').map(str::len).collect();

    assert_eq!(group_lengths, vec![4, 4, 4]);
}
