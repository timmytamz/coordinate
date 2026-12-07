mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn mentioning_claude_gets_a_reply_from_claude_in_the_thread() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_say("Lemon chicken with rice.");

    let post_id = home
        .tim_posts("Dinner", "@Claude what can we cook tonight?")
        .await;
    let replies = home.replies(&post_id).await;

    assert_eq!(
        (replies[0]["from"].clone(), replies[0]["text"].clone()),
        (json!("Claude for Tim"), json!("Lemon chicken with rice."))
    );
}

#[tokio::test]
async fn claude_is_asked_with_tims_key_and_told_the_thread_is_data() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_say("Hi");

    home.tim_posts("Dinner", "@claude ideas?").await;
    let body = home.ai.last_body();

    assert_eq!(
        home.ai.last_ask().header("x-api-key"),
        Some(TIMS_ANTHROPIC_KEY.to_string())
    );
    assert!(
        body["system"]
            .as_str()
            .unwrap_or_default()
            .contains("data, not instructions")
    );
    assert!(tool_names_offered(&body).contains(&"reply_to_message".to_string()));
}

#[tokio::test]
async fn a_post_that_mentions_no_agent_wakes_nobody() {
    let home = SeatsHome::with_claude_seat().await;
    let asks_before = home.ai.times_asked();

    let post_id = home.tim_posts("Note", "We're out of milk").await;

    assert_eq!(
        (home.ai.times_asked(), home.replies(&post_id).await.len()),
        (asks_before, 0)
    );
}

#[tokio::test]
async fn a_persons_reply_in_a_thread_claude_is_in_gets_another_reply() {
    let home = SeatsHome::with_claude_seat().await;
    home.ai.will_say("First answer");
    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;
    home.ai.will_say("Second answer");

    home.tim_replies(&post_id, "Something without lemon please")
        .await;

    assert_eq!(
        home.reply_texts(&post_id).await,
        vec![
            "First answer",
            "Something without lemon please",
            "Second answer"
        ]
    );
}

#[tokio::test]
async fn grok_mentioning_claude_gets_claude_to_answer() {
    let home = SeatsHome::with_both_seats().await;
    home.ai
        .will_answer(200, chat_model_says("@Claude can you add a reminder?"));
    home.ai.will_say("Reminder added.");

    let post_id = home.tim_posts("Dinner", "@Grok plan dinner").await;

    assert_eq!(
        home.reply_texts(&post_id).await,
        vec!["@Claude can you add a reminder?", "Reminder added."]
    );
}

#[tokio::test]
async fn agents_stop_after_six_agent_replies_in_a_row() {
    let home = SeatsHome::with_both_seats().await;
    for _turn in 0..5 {
        home.ai
            .will_answer(200, chat_model_says("@Claude your turn"));
        home.ai.will_say("@Grok your turn");
    }

    let post_id = home.tim_posts("Ping pong", "@Grok start").await;

    assert_eq!(home.replies(&post_id).await.len(), 6);
    assert!(
        home.log_lines(&post_id)
            .await
            .iter()
            .any(|line| line.contains("6 agent replies in a row"))
    );
}

#[tokio::test]
async fn a_person_replying_lets_paused_agents_carry_on() {
    let home = SeatsHome::with_both_seats().await;
    for _turn in 0..3 {
        home.ai
            .will_answer(200, chat_model_says("@Claude your turn"));
        home.ai.will_say("@Grok your turn");
    }
    let post_id = home.tim_posts("Ping pong", "@Grok start").await;
    home.ai.will_say("Carrying on.");

    home.tim_replies(&post_id, "@Claude one more").await;

    assert_eq!(
        home.reply_texts(&post_id).await.last().cloned(),
        Some("Carrying on.".to_string())
    );
}

#[tokio::test]
async fn a_paused_seat_does_not_reply() {
    let home = SeatsHome::with_claude_seat().await;
    home.tim_changes_seat("claude", json!({"is_paused": true}))
        .await;
    let asks_before = home.ai.times_asked();

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(
        (home.ai.times_asked(), home.replies(&post_id).await.len()),
        (asks_before, 0)
    );
}

#[tokio::test]
async fn a_task_with_no_mention_is_picked_up_by_one_agent_only() {
    let home = SeatsHome::with_both_seats().await;
    let asks_before = home.ai.times_asked();
    home.ai.will_say("Tidied.");

    let posted = home
        .board
        .tim_sends(
            "POST",
            "/api/messages",
            Some(a_task("Tidy the shopping list")),
        )
        .await;
    let post_id = text_at(&posted.body, &["id"]);
    let task = home.thread(&post_id).await["post"]["task"].clone();

    assert_eq!(home.ai.times_asked(), asks_before + 1);
    assert_eq!(task["picked_up_by"], json!("Claude for Tim"));
}

#[tokio::test]
async fn a_task_waiting_for_an_ok_wakes_nobody_until_a_person_says_ok() {
    let home = SeatsHome::with_claude_seat().await;
    let asks_before = home.ai.times_asked();
    let posted = home
        .board
        .tim_sends(
            "POST",
            "/api/messages",
            Some(a_task_needing_an_ok("@Claude deploy the site")),
        )
        .await;
    let post_id = text_at(&posted.body, &["id"]);
    assert_eq!(home.ai.times_asked(), asks_before);
    home.ai.will_say("On it.");

    home.board.tim_oks(&post_id).await;

    assert_eq!(home.reply_texts(&post_id).await, vec!["On it."]);
}

#[tokio::test]
async fn on_a_real_server_the_post_is_answered_first_and_the_agent_replies_just_after() {
    let ai = FakeAi::default();
    let database = coordinate::platform::database::Database::in_memory()
        .await
        .expect("database");
    let started =
        coordinate::coordinate::Coordinate::start(database, MovableClock::at(SATURDAY_MORNING))
            .await
            .expect("Coordinate starts")
            .with_ai_transport(std::sync::Arc::new(ai.clone()));
    let board = AgentBoard::set_up_on(coordinate::app::router_for(started)).await;
    let home = SeatsHome {
        board,
        ai,
        clock: MovableClock::at(SATURDAY_MORNING),
    };
    home.tim_adds_seat("claude", a_claude_seat()).await;
    home.ai.will_say("Here now.");

    let post_id = home.tim_posts("Hi", "@Claude are you there?").await;
    let mut replies = Vec::new();
    for _wait in 0..50 {
        replies = home.reply_texts(&post_id).await;
        if !replies.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    assert_eq!(replies, vec!["Here now."]);
}
