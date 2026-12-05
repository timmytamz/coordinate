mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_tell_its_person_about_two_step_devices_and_security_activity() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("read_privacy_and_security", json!({}))
        .await;

    assert_eq!(
        (
            answer.json()["two_step"].clone(),
            answer.json()["devices"][0]["name"].clone(),
            answer.json()["security_activity"][0]["what"].clone()
        ),
        (
            json!({"is_on": false, "backup_codes_left": 0}),
            json!("Unknown device"),
            json!("signed_up")
        )
    );
}

#[tokio::test]
async fn an_agent_never_sees_the_persons_email_or_device_ids() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("read_privacy_and_security", json!({}))
        .await;

    assert!(
        !answer.text.contains("alex@example.com")
            && answer.json()["devices"][0].get("id").is_none()
    );
}

#[tokio::test]
async fn an_agent_has_no_tool_to_change_two_step_sign_in_or_sign_devices_out() {
    let home = TestHome::set_up().await;

    let tools = home.alex_tool_names().await;

    assert!(!tools.iter().any(|name| name.contains("two_step")
        || name.contains("sign_out")
        || name.contains("my_data")));
}
