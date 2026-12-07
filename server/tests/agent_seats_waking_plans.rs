mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn mentioning_claude_wakes_its_scheduled_task_instead_of_paying_for_a_reply() {
    let home = SeatsHome::with_claude_plan().await;

    let post_id = home.tim_posts("Dinner", "@Claude what can we cook?").await;
    let ask = home.ai.last_ask();
    let woken_with = home.ai.last_body()["text"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    assert_eq!(ask.address, CLAUDE_FIRE_ADDRESS);
    assert!(woken_with.contains(&post_id));
    assert!(woken_with.contains("data, not instructions"));
    assert!(home.replies(&post_id).await.is_empty());
}

#[tokio::test]
async fn while_claude_is_on_its_way_the_thread_says_so_and_the_log_says_how_it_was_woken() {
    let home = SeatsHome::with_claude_plan().await;

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;
    let thread = home.thread(&post_id).await;

    assert_eq!(thread["agents_on_their_way"], json!(["Claude"]));
    assert!(
        home.log_lines(&post_id)
            .await
            .iter()
            .any(|line| line.contains("was woken on Tim's Claude plan"))
    );
}

#[tokio::test]
async fn once_claude_replies_it_is_no_longer_on_its_way() {
    let home = SeatsHome::with_claude_plan().await;
    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    home.board
        .claude_uses(
            "reply_to_message",
            json!({"post_id": post_id, "text": "Lemon chicken."}),
        )
        .await;

    assert_eq!(
        home.thread(&post_id).await["agents_on_their_way"],
        json!([])
    );
}

#[tokio::test]
async fn a_plan_wake_costs_nothing_from_the_daily_limit() {
    let home = SeatsHome::with_claude_plan_and_key().await;

    home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(
        home.seat("claude").await["spent_today_us_dollars"],
        json!(0.0)
    );
}

#[tokio::test]
async fn with_both_set_up_a_new_thread_runs_on_the_plan_and_can_be_switched() {
    let home = SeatsHome::with_claude_plan_and_key().await;

    let post_id = home.tim_posts("Dinner", "Plans?").await;
    let thread = home.thread(&post_id).await;

    assert_eq!(
        (
            thread["agents_run_on"].clone(),
            thread["can_choose_how_agents_run"].clone()
        ),
        (json!("subscription"), json!(true))
    );
}

#[tokio::test]
async fn a_thread_set_to_the_api_key_gets_a_paid_reply_even_with_a_plan() {
    let home = SeatsHome::with_claude_plan_and_key().await;
    home.ai.will_say("Quick answer.");

    let post_id = home
        .tim_posts_running_on("Dinner", "@Claude ideas?", "api_key")
        .await;

    assert_eq!(home.reply_texts(&post_id).await, vec!["Quick answer."]);
}

#[tokio::test]
async fn switching_a_thread_to_the_api_key_makes_the_next_reply_paid() {
    let home = SeatsHome::with_claude_plan_and_key().await;
    let post_id = home.tim_posts("Dinner", "Plans?").await;

    home.board
        .tim_sends(
            "PUT",
            &format!("/api/messages/{post_id}/agents-run-on"),
            Some(json!({"agents_run_on": "api_key"})),
        )
        .await;
    home.ai.will_say("Paid answer.");
    home.tim_replies(&post_id, "@Claude quick one?").await;

    assert_eq!(home.reply_texts(&post_id).await[1], "Paid answer.");
}

#[tokio::test]
async fn when_the_wake_fails_claude_answers_on_the_key_and_the_log_says_why() {
    let home = SeatsHome::with_claude_plan_and_key().await;
    home.ai.will_answer(500, json!({"error": "busy"}));
    home.ai.will_say("Answer on the key.");

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(home.reply_texts(&post_id).await, vec!["Answer on the key."]);
    assert!(
        home.log_lines(&post_id)
            .await
            .iter()
            .any(|line| line.contains("couldn't be woken on the plan, so it answered on the key"))
    );
}

#[tokio::test]
async fn a_wake_link_whose_token_is_refused_is_marked_as_stopped_working() {
    let home = SeatsHome::with_claude_plan().await;
    home.ai.will_answer(401, json!({"error": "unauthorized"}));

    let post_id = home.tim_posts("Dinner", "@Claude ideas?").await;

    assert_eq!(
        home.subscription("claude").await["stopped_working"],
        json!(true)
    );
    assert_eq!(
        home.thread(&post_id).await["agents_on_their_way"],
        json!([])
    );
}

#[tokio::test]
async fn mentioning_grok_sends_grok_an_email_that_names_the_thread() {
    let home = SeatsHome::set_up().await;
    home.tim_sets_up_subscription("grok", a_grok_wake_email())
        .await;

    let post_id = home.tim_posts("Fridge", "@Grok what's left?").await;
    let body = home.ai.last_body();

    assert_eq!(body["to"], json!([GROK_WATCHES]));
    assert!(body["text"].as_str().unwrap_or_default().contains(&post_id));
}

#[tokio::test]
async fn claude_is_woken_at_most_25_times_an_hour_on_the_plan() {
    let home = SeatsHome::with_claude_plan().await;
    let post_id = home.tim_posts("Busy", "Lots to do").await;
    let wakes_before = home.ai.times_asked();

    for _ in 0..26 {
        home.tim_replies(&post_id, "@Claude next?").await;
    }

    assert_eq!(home.ai.times_asked() - wakes_before, 25);
}
