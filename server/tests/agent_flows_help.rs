mod support;

use serde_json::{Value, json};
use support::*;

fn titles(topics: &Value) -> Vec<String> {
    topics
        .as_array()
        .expect("a list of topics")
        .iter()
        .map(|topic| text_at(topic, &["title"]))
        .collect()
}

#[tokio::test]
async fn an_agent_can_list_every_help_topic() {
    let home = TestHome::set_up().await;

    let answer = home.alex_agent_uses("read_help", json!({})).await;

    let getting_started = &answer.json()["sections"][0];
    assert_eq!(text_at(getting_started, &["title"]), "Getting started");
    assert!(
        titles(&getting_started["topics"]).contains(&"Photograph your food".to_string()),
        "{getting_started}"
    );
}

#[tokio::test]
async fn an_agent_can_read_one_help_topic_with_its_steps() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("read_help", json!({"topic": "photos"}))
        .await;

    let topic = &answer.json()["topic"];
    assert_eq!(text_at(topic, &["title"]), "Photograph your food");
    assert!(
        topic["steps"]
            .as_array()
            .is_some_and(|steps| steps.len() >= 3),
        "{topic}"
    );
}

#[tokio::test]
async fn an_agent_can_find_help_with_a_plain_word() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("read_help", json!({"topic": "how do I invite my partner"}))
        .await;

    assert_eq!(
        titles(&answer.json()["matches"])
            .first()
            .map(String::as_str),
        Some("Invite people or join a home")
    );
}

#[tokio::test]
async fn an_agent_is_told_plainly_when_help_has_no_answer() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("read_help", json!({"topic": "zzqx"}))
        .await;

    assert_eq!(
        (answer.json()["matches"].clone(), answer.is_error),
        (json!([]), false)
    );
    assert!(
        text_at(&answer.json(), &["note"]).contains("send_feedback"),
        "{}",
        answer.text
    );
}

#[tokio::test]
async fn an_add_on_adds_its_own_help_after_the_free_help() {
    let home = AddOnHome::set_up().await;

    let answer = home.home.alex_agent_uses("read_help", json!({})).await;
    let found = home
        .home
        .alex_agent_uses("read_help", json!({"topic": ADD_ON_HELP_TOPIC}))
        .await;

    assert_eq!(
        text_at(&answer.json()["sections"][2], &["title"]),
        ADD_ON_HELP_SECTION
    );
    assert_eq!(text_at(&found.json()["topic"], &["id"]), ADD_ON_HELP_TOPIC);
}
