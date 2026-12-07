mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn a_new_agentic_household_starts_with_four_steps_and_none_done() {
    let home = NewAgenticHome::set_up().await;

    let setup = home.setup_for(&home.tim).await;

    let steps: Vec<&str> = setup["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| step["step"].as_str().unwrap())
        .collect();
    assert_eq!(
        (steps, &setup["done_count"], &setup["next_step"]),
        (
            vec![
                "connect_your_ai",
                "add_a_second_ai",
                "how_agents_reply",
                "send_a_test_message"
            ],
            &json!(0),
            &json!("connect_your_ai")
        )
    );
}

#[tokio::test]
async fn connecting_your_own_ai_ticks_off_the_first_step() {
    let home = NewAgenticHome::set_up().await;
    home.connects_an_ai(&home.tim, "Claude").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(
        (
            &setup_step(&setup, "connect_your_ai")["is_done"],
            &setup_step(&setup, "connect_your_ai")["detail"]
        ),
        (&json!(true), &json!("Claude is connected."))
    );
}

#[tokio::test]
async fn someone_elses_ai_does_not_tick_off_your_first_step() {
    let home = NewAgenticHome::set_up().await;
    home.connects_an_ai(&home.sam, "Grok").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(
        setup_step(&setup, "connect_your_ai")["is_done"],
        json!(false)
    );
}

#[tokio::test]
async fn one_ai_is_not_enough_for_the_second_step() {
    let home = NewAgenticHome::set_up().await;
    home.connects_an_ai(&home.tim, "Claude").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(
        setup_step(&setup, "add_a_second_ai")["is_done"],
        json!(false)
    );
}

#[tokio::test]
async fn two_connected_ais_tick_off_the_second_step_for_everyone() {
    let home = NewAgenticHome::set_up().await;
    home.connects_an_ai(&home.tim, "Claude").await;
    home.connects_an_ai(&home.sam, "Grok").await;

    let setup = home.setup_for(&home.sam).await;

    assert_eq!(
        setup_step(&setup, "add_a_second_ai")["detail"],
        json!("2 AIs connected: Claude and Grok.")
    );
}

#[tokio::test]
async fn skipping_a_step_counts_it_as_handled_and_says_it_was_skipped() {
    let home = NewAgenticHome::set_up().await;
    home.skips(&home.tim, "add_a_second_ai").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(
        (
            &setup["done_count"],
            &setup_step(&setup, "add_a_second_ai")["is_skipped"]
        ),
        (&json!(1), &json!(true))
    );
}

#[tokio::test]
async fn skipping_a_step_is_only_for_the_person_who_skipped_it() {
    let home = NewAgenticHome::set_up().await;
    home.skips(&home.tim, "add_a_second_ai").await;

    let setup = home.setup_for(&home.sam).await;

    assert_eq!(setup["done_count"], json!(0));
}

#[tokio::test]
async fn an_unknown_step_cant_be_skipped() {
    let home = NewAgenticHome::set_up().await;

    let reply = home.skips(&home.tim, "launch_the_rockets").await;

    assert_eq!(reply.status, 422);
}

#[tokio::test]
async fn hiding_the_setup_is_remembered_for_that_person_only() {
    let home = NewAgenticHome::set_up().await;
    home.sends(&home.tim, "/api/agentic-setup/hide").await;

    let hidden = (
        home.setup_for(&home.tim).await["is_hidden"].clone(),
        home.setup_for(&home.sam).await["is_hidden"].clone(),
    );

    assert_eq!(hidden, (json!(true), json!(false)));
}

#[tokio::test]
async fn showing_the_setup_again_brings_it_back() {
    let home = NewAgenticHome::set_up().await;
    home.sends(&home.tim, "/api/agentic-setup/hide").await;
    home.sends(&home.tim, "/api/agentic-setup/show").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(setup["is_hidden"], json!(false));
}

#[tokio::test]
async fn every_step_handled_means_the_setup_is_finished() {
    let home = NewAgenticHome::set_up().await;
    home.connects_an_ai(&home.tim, "Claude").await;
    home.connects_an_ai(&home.sam, "Grok").await;
    home.skips(&home.tim, "how_agents_reply").await;
    home.skips(&home.tim, "send_a_test_message").await;

    let setup = home.setup_for(&home.tim).await;

    assert_eq!(
        (
            &setup["done_count"],
            &setup["is_finished"],
            &setup["next_step"]
        ),
        (&json!(4), &json!(true), &json!(null))
    );
}

#[tokio::test]
async fn an_ordinary_household_has_no_agent_setup() {
    let app = fresh_app().await;
    let tim = Person::signs_up(&app, "Tim").await;
    let household = tim.starts_household("Our place").await;

    let reply = tim
        .in_household(&household.id, "GET", "/api/agentic-setup", None)
        .await;

    assert_eq!(reply.status, 403);
}

#[tokio::test]
async fn tim_sees_his_own_key_as_how_claude_replies() {
    let home = SeatsHome::with_claude_seat().await;

    let setup = setup_seen_by(&home.board.tim, &home.board.household_id).await;

    assert_eq!(
        setup_step(&setup, "how_agents_reply")["detail"],
        json!("Claude replies on your API key, up to US$1.00 a day.")
    );
}

#[tokio::test]
async fn sam_is_told_tim_pays_for_the_replies_sam_asks_for() {
    let home = SeatsHome::with_claude_seat().await;

    let setup = setup_seen_by(&home.board.sam, &home.board.household_id).await;

    assert_eq!(
        setup_step(&setup, "how_agents_reply")["detail"],
        json!(
            "Done by Tim. Tim pays for Claude’s replies, including ones you ask for, up to US$1.00 a day. Tim’s key is never shown."
        )
    );
}

#[tokio::test]
async fn a_plan_ticks_off_how_agents_reply_at_no_extra_cost() {
    let home = SeatsHome::with_claude_plan().await;

    let setup = setup_seen_by(&home.board.tim, &home.board.household_id).await;

    assert_eq!(
        setup_step(&setup, "how_agents_reply")["detail"],
        json!("Claude replies on Tim's Claude plan, at no extra cost.")
    );
}

#[tokio::test]
async fn the_setup_never_shows_anyones_key() {
    let home = SeatsHome::with_claude_seat().await;

    let setup = setup_seen_by(&home.board.sam, &home.board.household_id).await;

    assert!(!setup.to_string().contains(TIMS_ANTHROPIC_KEY));
}
