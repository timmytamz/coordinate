mod support;

use axum::http::StatusCode;
use coordinate::app::router_for;
use coordinate::coordinate::Coordinate;
use support::*;

#[tokio::test]
async fn the_command_line_rescue_turns_off_two_step_so_a_password_works_again() {
    let clock = MovableClock::at(SATURDAY_MORNING);
    let coordinate = Coordinate::start(
        Database::in_memory().await.expect("database"),
        clock.clone(),
    )
    .await
    .expect("coordinate");
    let home = HomeWithClock::set_up_on(router_for(coordinate.clone()), clock).await;
    home.alex_turns_on_two_step().await;

    let found = coordinate
        .turn_off_two_step_for_email(" Alex@Example.com ")
        .await
        .expect("turned off");
    let reply = sign_in(&home.app, &email_for("Alex"), PASSWORD).await;

    assert_eq!(
        (
            found,
            reply.status,
            reply.session.is_some(),
            reply.body.get("two_step_needed").cloned()
        ),
        (true, StatusCode::OK, true, None::<serde_json::Value>)
    );
}

#[tokio::test]
async fn the_command_line_rescue_says_when_no_account_has_that_email() {
    let coordinate = Coordinate::start(
        Database::in_memory().await.expect("database"),
        MovableClock::at(SATURDAY_MORNING),
    )
    .await
    .expect("coordinate");

    let found = coordinate
        .turn_off_two_step_for_email("nobody@example.com")
        .await
        .expect("checked");

    assert!(!found);
}
