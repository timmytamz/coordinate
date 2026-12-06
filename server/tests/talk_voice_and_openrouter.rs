mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

async fn openrouter_linked() -> TalkHome {
    let talk = TalkHome::set_up().await;
    talk.ai.will_answer(200, chat_model_says("Hi"));
    talk.alex_links(json!({"provider": "openrouter", "key": "sk-or-test"}))
        .await;
    talk
}

#[tokio::test]
async fn an_openrouter_ai_can_read_replies_aloud_in_a_natural_voice() {
    let talk = openrouter_linked().await;

    let reply = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(reply.body["linked"]["can_speak"], json!(true));
}

#[tokio::test]
async fn a_claude_key_cannot_read_replies_aloud_so_the_device_voice_is_used() {
    let talk = TalkHome::with_claude_linked().await;

    let reply = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(reply.body["linked"]["can_speak"], json!(false));
}

#[tokio::test]
async fn speaking_a_reply_asks_kokoro_through_openrouter_for_the_voice() {
    let talk = openrouter_linked().await;
    talk.ai.will_send_audio(b"ID3-fake-mp3");

    let reply = talk
        .as_alex(
            "POST",
            "/api/talk/speech",
            Some(json!({"text": "Sam has the bins."})),
        )
        .await;
    let body = talk.ai.last_body();

    assert_eq!(
        (
            reply.status,
            talk.ai.last_ask().address,
            body["model"].clone(),
            body["voice"].clone()
        ),
        (
            StatusCode::OK,
            "https://openrouter.ai/api/v1/audio/speech".to_string(),
            json!("hexgrad/kokoro-82m"),
            json!("af_heart")
        )
    );
}

#[tokio::test]
async fn speaking_with_an_ai_that_has_no_voice_is_refused() {
    let talk = TalkHome::with_claude_linked().await;

    let reply = talk
        .as_alex("POST", "/api/talk/speech", Some(json!({"text": "Hi"})))
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn signing_in_with_openrouter_starts_at_openrouter_with_a_challenge() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .as_alex("POST", "/api/talk/openrouter/start", None)
        .await;
    let address = text_at(&reply.body, &["address"]);

    assert_eq!(
        (
            address.starts_with("https://openrouter.ai/auth?callback_url="),
            address.contains("code_challenge_method=S256")
        ),
        (true, true)
    );
}

#[tokio::test]
async fn finishing_openrouter_sign_in_trades_the_code_for_a_key_and_links_it() {
    let talk = TalkHome::set_up().await;
    talk.as_alex("POST", "/api/talk/openrouter/start", None)
        .await;
    talk.ai
        .will_answer(200, json!({"key": "sk-or-from-sign-in"}));
    talk.ai.will_answer(200, chat_model_says("Hi"));

    let finished = talk
        .as_alex(
            "POST",
            "/api/talk/openrouter/finish",
            Some(json!({"code": "openrouter-code-123"})),
        )
        .await;
    let exchange = &talk.ai.asks()[0];
    let linked = talk.as_alex("GET", "/api/talk/ai", None).await;

    assert_eq!(
        (
            finished.status,
            exchange.address.as_str(),
            linked.body["linked"]["provider"].clone()
        ),
        (
            StatusCode::OK,
            "https://openrouter.ai/api/v1/auth/keys",
            json!("openrouter")
        )
    );
}

#[tokio::test]
async fn finishing_openrouter_sign_in_without_starting_it_is_refused() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .as_alex(
            "POST",
            "/api/talk/openrouter/finish",
            Some(json!({"code": "openrouter-code-123"})),
        )
        .await;

    assert_eq!(
        (reply.status, talk.ai.times_asked()),
        (StatusCode::UNPROCESSABLE_ENTITY, 0)
    );
}

#[tokio::test]
async fn openrouter_sign_in_comes_back_to_this_copys_talk_page() {
    let talk = TalkHome::set_up().await;

    let reply = talk
        .as_alex("POST", "/api/talk/openrouter/start", None)
        .await;

    assert!(
        text_at(&reply.body, &["address"]).contains("callback_url=http%3A%2F%2Flocalhost%2Ftalk")
    );
}
