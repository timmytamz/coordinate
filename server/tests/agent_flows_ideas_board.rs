mod support;

use serde_json::{Value, json};
use support::*;

async fn alex_agent_puts_on_board(sharing: &SharingHome, message: &str) -> Value {
    sharing
        .home
        .alex_agent_uses(
            "send_feedback",
            json!({"kind": "idea", "message": message, "share_with_team": true, "show_on_board": true}),
        )
        .await
        .json()
}

async fn tim_approves_everything_waiting(sharing: &SharingHome) {
    let waiting = sharing.team.inbox_for_tim("?board=waiting").await.body;
    for item in waiting["items"].as_array().unwrap() {
        sharing
            .team
            .triage(item["id"].as_str().unwrap(), json!({"on_board": true}))
            .await;
    }
}

async fn idea_on_the_board(sharing: &SharingHome, message: &str) -> String {
    alex_agent_puts_on_board(sharing, message).await;
    tim_approves_everything_waiting(sharing).await;
    let board = sharing
        .home
        .alex_agent_uses("read_ideas_board", json!({}))
        .await
        .json();
    board["ideas"][0]["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn an_agent_can_ask_for_the_persons_idea_to_go_on_the_ideas_board() {
    let sharing = SharingHome::set_up().await;

    let sent = alex_agent_puts_on_board(&sharing, "Dark mode").await;

    assert_eq!(
        (
            sent["asked_for_board"].clone(),
            sharing.what_the_team_was_sent()[0]["show_on_board"].clone()
        ),
        (json!(true), json!(true))
    );
}

#[tokio::test]
async fn an_agent_can_read_the_ideas_board_with_the_most_wanted_first() {
    let sharing = SharingHome::set_up().await;
    alex_agent_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;

    let board = sharing
        .home
        .alex_agent_uses("read_ideas_board", json!({"sort": "votes"}))
        .await
        .json();

    assert_eq!(board["ideas"][0]["message"], json!("Dark mode"));
}

#[tokio::test]
async fn an_agent_can_vote_for_an_idea_for_the_person() {
    let sharing = SharingHome::set_up().await;
    let idea = idea_on_the_board(&sharing, "Dark mode").await;

    let vote = sharing
        .home
        .alex_agent_uses("vote_on_idea", json!({"idea_id": idea}))
        .await
        .json();

    assert_eq!(vote, json!({"votes": 1, "has_my_vote": true}));
}

#[tokio::test]
async fn an_agent_can_take_back_the_persons_vote() {
    let sharing = SharingHome::set_up().await;
    let idea = idea_on_the_board(&sharing, "Dark mode").await;
    sharing
        .home
        .alex_agent_uses("vote_on_idea", json!({"idea_id": idea}))
        .await;

    let vote = sharing
        .home
        .alex_agent_uses("take_back_vote", json!({"idea_id": idea}))
        .await
        .json();

    assert_eq!(vote, json!({"votes": 0, "has_my_vote": false}));
}

#[tokio::test]
async fn an_agent_can_take_the_persons_idea_off_the_board() {
    let sharing = SharingHome::set_up().await;
    let sent = alex_agent_puts_on_board(&sharing, "Dark mode").await;
    tim_approves_everything_waiting(&sharing).await;

    let taken_off = sharing
        .home
        .alex_agent_uses(
            "take_feedback_off_board",
            json!({"feedback_id": sent["id"]}),
        )
        .await
        .json();

    let board = sharing
        .home
        .alex_agent_uses("read_ideas_board", json!({}))
        .await
        .json();
    assert_eq!(
        (
            taken_off["asked_for_board"].clone(),
            board["ideas"].as_array().unwrap().len()
        ),
        (json!(false), 0)
    );
}

#[tokio::test]
async fn tims_agent_can_put_an_idea_that_asked_for_it_on_the_board() {
    let team = TeamSite::open().await;
    let mut submission = team_submission("Dark mode");
    submission["show_on_board"] = json!(true);
    let id = team.receives_from(SENDER_NETWORK, submission).await.body["id"].clone();
    let household = team.tim.starts_household("Tim's place").await;
    let key = team.tim.new_agent_key(&household.id).await;

    let updated = agent_uses(
        &team.app,
        &key,
        "update_shared_feedback",
        json!({"feedback_id": id, "on_board": true}),
    )
    .await
    .json();

    assert_eq!(updated["on_board"], json!(true));
}
