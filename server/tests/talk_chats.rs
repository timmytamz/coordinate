mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn your_chats_are_listed_newest_first_with_a_title_from_what_you_said() {
    let talk = TalkHome::with_claude_linked().await;
    talk.alex_says("Who has the bins this week?").await;
    talk.alex_says("What can we cook tonight?").await;

    let reply = talk.as_alex("GET", "/api/talk/chats", None).await;

    assert_eq!(
        (
            reply.body[0]["title"].clone(),
            reply.body[1]["title"].clone()
        ),
        (
            json!("What can we cook tonight?"),
            json!("Who has the bins this week?")
        )
    );
}

#[tokio::test]
async fn your_partner_cannot_read_your_chats() {
    let talk = TalkHome::with_claude_linked().await;
    let said = talk.alex_says("Plan a surprise dinner").await;

    let sams_list = talk.as_sam("GET", "/api/talk/chats", None).await;
    let sams_look = talk
        .as_sam(
            "GET",
            &format!("/api/talk/chats/{}", text_at(&said.body, &["chat_id"])),
            None,
        )
        .await;

    assert_eq!(
        (sams_list.body.as_array().map(Vec::len), sams_look.status),
        (Some(0), StatusCode::NOT_FOUND)
    );
}

#[tokio::test]
async fn clearing_your_chats_deletes_them_all() {
    let talk = TalkHome::with_claude_linked().await;
    talk.alex_says("Who has the bins this week?").await;

    talk.as_alex("DELETE", "/api/talk/chats", None).await;
    let reply = talk.as_alex("GET", "/api/talk/chats", None).await;

    assert_eq!(reply.body, json!([]));
}

#[tokio::test]
async fn a_long_first_message_makes_a_short_title() {
    let talk = TalkHome::with_claude_linked().await;
    talk.alex_says("Could you please plan dinners for the two of us from Monday to Friday next week with a budget of one hundred and twenty dollars").await;

    let reply = talk.as_alex("GET", "/api/talk/chats", None).await;

    assert_eq!(
        reply.body[0]["title"],
        json!("Could you please plan dinners for the two of us from…")
    );
}

#[tokio::test]
async fn chats_older_than_thirty_days_are_deleted() {
    let talk = TalkHome::with_claude_linked().await;
    talk.alex_says("Who has the bins this week?").await;

    talk.clock.move_on(chrono::Duration::days(31));
    let alex_a_month_later = Person::signs_in(&talk.home.app, "Alex").await;
    let household = &talk.home.household_id;
    alex_a_month_later
        .in_household(
            household,
            "POST",
            "/api/talk/said",
            Some(json!({"text": "What can we cook tonight?"})),
        )
        .await;
    let reply = alex_a_month_later
        .in_household(household, "GET", "/api/talk/chats", None)
        .await;

    assert_eq!(reply.body.as_array().map(Vec::len), Some(1));
}
