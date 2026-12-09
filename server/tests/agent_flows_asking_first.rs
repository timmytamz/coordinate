mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

const DELETE_OUR_PLACE: (&str, &str) = ("delete_household", r#"{"confirm_name":"Our place"}"#);

fn arguments_of(tool: (&str, &str)) -> serde_json::Value {
    serde_json::from_str(tool.1).expect("tool arguments")
}

async fn alex_agent_tries(home: &TestHome, tool: (&str, &str)) -> ToolAnswer {
    home.alex_agent_uses(tool.0, arguments_of(tool)).await
}

#[tokio::test]
async fn an_agent_must_wait_for_its_person_before_deleting_the_household() {
    let home = TestHome::set_up().await;

    let answer = alex_agent_tries(&home, DELETE_OUR_PLACE).await;

    assert!(answer.is_error);
    assert!(answer.text.contains("tap Allow once"), "{}", answer.text);
    assert!(home.household_still_exists().await);
}

#[tokio::test]
async fn the_person_sees_what_their_agent_wants_in_words_coordinate_wrote() {
    let home = TestHome::set_up().await;

    alex_agent_tries(&home, DELETE_OUR_PLACE).await;
    let asks = home.alex_asks().await;

    assert_eq!(
        (
            text_at(&asks[0], &["state"]),
            text_at(&asks[0], &["wants"]),
            text_at(&asks[0], &["question"]),
            asks[0]["cannot_be_undone"].clone(),
        ),
        (
            "waiting".to_string(),
            "Your AI wants to delete Our place".to_string(),
            "Let your AI delete Our place?".to_string(),
            json!(true),
        )
    );
}

#[tokio::test]
async fn an_agent_can_delete_the_household_once_its_person_taps_allow_once() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses_once_allowed(DELETE_OUR_PLACE.0, arguments_of(DELETE_OUR_PLACE))
        .await;

    assert!(!answer.is_error, "{}", answer.text);
    assert!(!home.household_still_exists().await);
}

#[tokio::test]
async fn allow_once_is_used_up_by_the_first_backup_download() {
    let home = TestHome::set_up().await;
    let first = home
        .alex_agent_uses_once_allowed("download_backup", json!({}))
        .await;

    let second = home.alex_agent_uses("download_backup", json!({})).await;

    assert_eq!((first.is_error, second.is_error), (false, true));
    assert_eq!(states_of(&home.alex_asks().await), vec!["waiting", "done"]);
}

#[tokio::test]
async fn an_agent_told_no_changes_nothing_and_cannot_ask_again_for_an_hour() {
    let home = TestHome::set_up().await;
    alex_agent_tries(&home, DELETE_OUR_PLACE).await;
    home.alex_answers(REFUSE).await;

    let answer = alex_agent_tries(&home, DELETE_OUR_PLACE).await;

    assert!(answer.text.contains("said no"), "{}", answer.text);
    assert!(home.household_still_exists().await);
    assert_eq!(states_of(&home.alex_asks().await), vec!["said_no"]);
}

#[tokio::test]
async fn asking_again_while_waiting_makes_no_second_ask_and_no_second_ping() {
    let home = TestHome::set_up().await;

    alex_agent_tries(&home, DELETE_OUR_PLACE).await;
    let again = alex_agent_tries(&home, DELETE_OUR_PLACE).await;

    let pings = home
        .alex
        .in_household(&home.household_id, "GET", "/api/pings", None)
        .await
        .body;
    assert!(again.text.contains("Still waiting"), "{}", again.text);
    assert_eq!(home.alex_asks().await.len(), 1);
    assert_eq!(
        pings["for_you"].as_array().map(Vec::len),
        Some(1),
        "{pings}"
    );
}

#[tokio::test]
async fn allow_once_for_one_backup_does_not_cover_a_different_backup() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;
    let mut other_backup = backup.clone();
    other_backup["chores"] = json!([]);
    filled
        .home
        .alex_agent_uses_once_allowed("restore_backup", json!({"backup": backup, "confirm": true}))
        .await;

    let answer = filled
        .home
        .alex_agent_uses(
            "restore_backup",
            json!({"backup": other_backup, "confirm": true}),
        )
        .await;

    assert!(answer.is_error);
    assert!(answer.text.contains("tap Allow once"), "{}", answer.text);
}

#[tokio::test]
async fn previewing_a_restore_needs_no_tap() {
    let filled = FilledHome::set_up().await;
    let backup = filled.alex_downloads_backup().await;

    let preview = filled
        .home
        .alex_agent_uses("restore_backup", json!({"backup": backup}))
        .await;

    assert!(!preview.is_error, "{}", preview.text);
    assert!(filled.home.alex_asks().await.is_empty());
}

#[tokio::test]
async fn making_an_owner_and_inviting_people_each_wait_for_a_tap() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;

    let owner = home
        .alex_agent_uses("make_owner", json!({"person_id": sam_id}))
        .await;
    let link = home.alex_agent_uses("invite_link", json!({})).await;
    let code = home.alex_agent_uses("make_join_code", json!({})).await;
    let agent_invite = home
        .alex_agent_uses("invite_an_agent", json!({"whose": "someone_else"}))
        .await;

    let wanted: Vec<String> = home
        .alex_asks()
        .await
        .iter()
        .map(|ask| text_at(ask, &["wants"]))
        .collect();
    assert!(owner.is_error && link.is_error && code.is_error && agent_invite.is_error);
    assert_eq!(
        wanted,
        vec![
            "Your AI wants to make a new join code",
            "Your AI wants to make an invite link",
            "Your AI wants to make Sam an owner",
        ]
    );
}

#[tokio::test]
async fn connecting_your_own_ai_needs_no_tap() {
    let home = TestHome::set_up().await;

    let answer = home
        .alex_agent_uses("invite_an_agent", json!({"whose": "mine"}))
        .await;

    assert!(!answer.is_error, "{}", answer.text);
}

#[tokio::test]
async fn an_agent_can_read_where_its_asks_stand_but_can_never_answer_them() {
    let home = TestHome::set_up().await;
    alex_agent_tries(&home, DELETE_OUR_PLACE).await;
    let ask_id = text_at(&home.alex_asks().await[0], &["id"]);

    let allowing = home
        .as_alex("POST", &format!("/api/asks/{ask_id}/allow"), None)
        .await;
    let listed = home
        .alex_agent_uses("list_asks_for_my_person", json!({}))
        .await;

    assert_eq!(allowing.status, StatusCode::FORBIDDEN);
    assert_eq!(listed.json()["asks"][0]["state"], json!("waiting"));
}

#[tokio::test]
async fn at_most_five_asks_can_wait_for_one_person() {
    let filled = FilledHome::set_up().await;
    let home = &filled.home;
    let backup = filled.alex_downloads_backup().await;
    alex_agent_tries(home, DELETE_OUR_PLACE).await;
    home.alex_agent_uses("download_backup", json!({})).await;
    home.alex_agent_uses("invite_link", json!({})).await;
    home.alex_agent_uses("make_join_code", json!({})).await;
    home.alex_agent_uses("restore_backup", json!({"backup": backup, "confirm": true}))
        .await;

    let mut another = filled.alex_downloads_backup().await;
    another["chores"] = json!([]);
    let sixth = home
        .alex_agent_uses(
            "restore_backup",
            json!({"backup": another, "confirm": true}),
        )
        .await;

    assert!(sixth.text.contains("5 things"), "{}", sixth.text);
    assert_eq!(home.alex_asks().await.len(), 5);
}

#[tokio::test]
async fn an_agent_must_wait_for_its_person_before_removing_someone() {
    let home = TestHome::set_up().await;
    let (sam_id, _) = home.invite_sam().await;

    let answer = home
        .alex_agent_uses("remove_person", json!({"person_id": sam_id}))
        .await;

    let people = home.people_in_dashboard().await;
    assert!(answer.is_error);
    assert_eq!(people.as_array().map(Vec::len), Some(2));
    assert_eq!(
        text_at(&home.alex_asks().await[0], &["wants"]),
        "Your AI wants to remove Sam from Our place"
    );
}

#[tokio::test]
async fn an_agent_must_wait_for_its_person_before_downloading_a_spreadsheet() {
    let filled = FilledHome::set_up().await;

    let answer = filled
        .home
        .alex_agent_uses("download_spreadsheet", json!({"list": "shopping"}))
        .await;

    assert!(answer.is_error);
    assert_eq!(
        text_at(&filled.home.alex_asks().await[0], &["wants"]),
        "Your AI wants to download the shopping list as a spreadsheet"
    );
}

#[tokio::test]
async fn allow_once_for_the_shopping_spreadsheet_does_not_cover_the_chores_one() {
    let filled = FilledHome::set_up().await;
    filled
        .home
        .alex_agent_uses_once_allowed("download_spreadsheet", json!({"list": "shopping"}))
        .await;

    let chores = filled
        .home
        .alex_agent_uses("download_spreadsheet", json!({"list": "chores"}))
        .await;

    assert!(chores.is_error);
}
