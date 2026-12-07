mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn linking_a_claude_key_checks_it_with_claude_before_saving() {
    let talk = TalkHome::set_up().await;
    talk.ai.will_say("Hello");

    let reply = talk
        .alex_links(json!({"provider": "anthropic", "key": ALEXS_CLAUDE_KEY}))
        .await;

    let ask = talk.ai.last_ask();
    assert_eq!(
        (reply.status, ask.address.as_str(), ask.header("x-api-key")),
        (
            StatusCode::OK,
            "https://api.anthropic.com/v1/messages",
            Some(ALEXS_CLAUDE_KEY.to_string())
        )
    );
}

#[tokio::test]
async fn a_key_the_ai_refuses_is_not_saved_and_says_which_ai_refused_it() {
    let talk = TalkHome::set_up().await;
    talk.ai.will_answer(
        401,
        json!({"type": "error", "error": {"type": "authentication_error"}}),
    );

    let reply = talk
        .alex_links(json!({"provider": "anthropic", "key": "sk-ant-wrong"}))
        .await;
    let linked = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(
        (
            reply.status,
            text_at(&reply.body, &["error"]),
            linked.body["linked"].clone()
        ),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Claude said this key isn't valid. Check you copied all of it.".to_string(),
            json!(null)
        )
    );
}

#[tokio::test]
async fn your_linked_ai_shows_its_name_and_model_but_never_the_key() {
    let talk = TalkHome::with_claude_linked().await;

    let reply = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(
        (
            reply.body["linked"]["provider"].clone(),
            reply.body["linked"]["name"].clone(),
            reply.body["linked"]["model"].clone(),
            reply.body.to_string().contains(ALEXS_CLAUDE_KEY),
        ),
        (
            json!("anthropic"),
            json!("Claude"),
            json!("claude-opus-5-5"),
            false
        )
    );
}

#[tokio::test]
async fn your_partner_has_no_ai_until_they_link_their_own() {
    let talk = TalkHome::with_claude_linked().await;

    let reply = talk.as_sam("GET", "/api/talk/ai", None).await;

    assert_eq!(reply.body["linked"], json!(null));
}

#[tokio::test]
async fn unlinking_forgets_the_ai_straight_away() {
    let talk = TalkHome::with_claude_linked().await;

    talk.as_alex("DELETE", "/api/talk/ai", None).await;
    let reply = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(reply.body["linked"], json!(null));
}

#[tokio::test]
async fn a_home_computer_ai_is_not_offered_on_a_copy_in_the_cloud_but_is_at_home() {
    let talk = TalkHome::set_up().await;

    let reply = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(reply.body["home_ai_allowed"], json!(true));
}

#[tokio::test]
async fn linking_needs_you_to_be_signed_in_to_the_dashboard() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .home
        .as_alex(
            "PUT",
            "/api/talk/ai",
            Some(json!({"provider": "anthropic", "key": ALEXS_CLAUDE_KEY})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_unknown_ai_is_refused() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .alex_links(json!({"provider": "skynet", "key": "anything"}))
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_key_line_with_no_key_is_refused_without_asking_the_ai() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .alex_links(json!({"provider": "openai", "key": "  "}))
        .await;

    assert_eq!(
        (reply.status, talk.ai.times_asked()),
        (StatusCode::UNPROCESSABLE_ENTITY, 0)
    );
}

#[tokio::test]
async fn a_grok_key_is_checked_at_xai_with_a_bearer_header() {
    let talk = TalkHome::set_up().await;
    talk.ai.will_answer(200, chat_model_says("Hi"));

    talk.alex_links(json!({"provider": "xai", "key": "xai-test-key"}))
        .await;

    let ask = talk.ai.last_ask();
    assert_eq!(
        (ask.address.as_str(), ask.header("authorization")),
        (
            "https://api.x.ai/v1/chat/completions",
            Some("Bearer xai-test-key".to_string())
        )
    );
}

#[tokio::test]
async fn you_can_pick_your_own_model() {
    let talk = TalkHome::set_up().await;
    talk.ai.will_say("Hi");

    talk.alex_links(
        json!({"provider": "anthropic", "key": ALEXS_CLAUDE_KEY, "model": "claude-haiku-5-5"}),
    )
    .await;

    assert_eq!(talk.ai.last_body()["model"], json!("claude-haiku-5-5"));
}
