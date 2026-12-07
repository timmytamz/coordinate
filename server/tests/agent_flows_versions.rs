mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_read_which_version_its_home_runs() {
    let home = UpdateHome::running(NEXT_VERSION).await;

    let answer = home.pings.sam_agent_uses("read_version", json!({})).await;

    assert_eq!(
        (answer.is_error, answer.json()["build"].clone()),
        (false, json!("Coordinate v1.7.0"))
    );
}

#[tokio::test]
async fn an_agent_can_read_whats_new() {
    let home = UpdateHome::running(NEXT_VERSION).await;

    let answer = home.pings.sam_agent_uses("read_whats_new", json!({})).await;

    assert_eq!(
        answer.json()["products"][0]["releases"][0]["changes"],
        json!([NEXT_CHANGE])
    );
}

#[tokio::test]
async fn an_agent_hears_about_an_update_in_the_persons_notifications() {
    let mut home = UpdateHome::running(CURRENT_VERSION).await;
    home.updates_to(NEXT_VERSION).await;
    home.someone_opens_coordinate().await;

    let read = home
        .pings
        .sam_agent_uses("read_notifications", json!({}))
        .await;

    assert_eq!(
        (
            text_at(&read.json()["items"][0], &["kind"]),
            text_at(&read.json()["items"][0], &["title"])
        ),
        ("update".to_string(), UPDATING_TITLE.to_string())
    );
}
