mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn leaving_the_household_forgets_your_ai_and_your_chats() {
    let talk = TalkHome::set_up().await;
    talk.sam_links_and_chats().await;

    talk.as_sam("POST", "/api/household/leave", None).await;

    assert_eq!(talk.rows_kept_for_talk().await, 0);
}

#[tokio::test]
async fn deleting_your_account_forgets_your_ai_and_your_chats() {
    let talk = TalkHome::set_up().await;
    talk.sam_links_and_chats().await;

    talk.sam
        .send(
            "DELETE",
            "/api/account",
            Some(json!({"password": PASSWORD})),
        )
        .await;

    assert_eq!(talk.rows_kept_for_talk().await, 0);
}

#[tokio::test]
async fn deleting_the_household_forgets_your_ai_and_chats() {
    let talk = TalkHome::with_claude_linked().await;
    talk.alex_says("Who has the bins?").await;
    talk.as_sam("POST", "/api/household/leave", None).await;

    talk.as_alex(
        "DELETE",
        "/api/household",
        Some(json!({"name": "Our place"})),
    )
    .await;

    assert_eq!(talk.rows_kept_for_talk().await, 0);
}
