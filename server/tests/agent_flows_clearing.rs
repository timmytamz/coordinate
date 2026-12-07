mod support;

use serde_json::{Value, json};
use support::*;

fn food(name: &str, place: &str) -> Value {
    json!({"name": name, "place": place, "quantity": 1})
}

fn names_of(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|entry| text_at(entry, &["name"]))
        .collect()
}

async fn stock_fridge_and_freezer(home: &TestHome) {
    let groceries =
        json!({"items": [food("Milk", "fridge"), food("Eggs", "fridge"), food("Peas", "freezer")]});
    home.alex_agent_uses("add_items", groceries).await;
}

async fn names_in(home: &TestHome, place: &str) -> Vec<String> {
    names_of(
        &home
            .alex_agent_uses("list_inventory", json!({"place": place}))
            .await
            .json(),
    )
}

async fn undo_all(home: &TestHome, receipt: &Value) -> ToolAnswer {
    home.alex_agent_uses(
        "undo_change",
        json!({"change_ids": receipt["change_ids"].clone()}),
    )
    .await
}

#[tokio::test]
async fn an_agent_can_clear_the_fridge_and_put_it_all_back() {
    let home = TestHome::set_up().await;
    stock_fridge_and_freezer(&home).await;

    let cleared = home
        .alex_agent_uses("clear_place", json!({"place": "fridge"}))
        .await
        .json();
    let fridge_after_clearing = names_in(&home, "fridge").await;
    let freezer_after_clearing = names_in(&home, "freezer").await;
    undo_all(&home, &cleared).await;

    assert_eq!(
        (
            cleared["cleared"].clone(),
            fridge_after_clearing,
            freezer_after_clearing,
            names_in(&home, "fridge").await
        ),
        (
            json!(2),
            Vec::<String>::new(),
            vec!["Peas".to_string()],
            vec!["Milk".to_string(), "Eggs".to_string()]
        )
    );
}

#[tokio::test]
async fn an_agent_can_move_an_item_to_the_freezer_and_remove_it() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_item", milk()).await;

    let moved = home
        .alex_agent_uses(
            "change_item",
            json!({"name": "Milk", "place": "freezer", "use_by": null, "unit": "L"}),
        )
        .await
        .json();
    let removed = home
        .alex_agent_uses("remove_item", json!({"name": "Milk"}))
        .await;

    assert_eq!(
        (
            moved["place"].clone(),
            moved["use_by"].clone(),
            removed.is_error,
            names_in(&home, "freezer").await
        ),
        (json!("freezer"), json!(null), false, Vec::<String>::new())
    );
}

#[tokio::test]
async fn an_agent_can_take_one_thing_off_the_shopping_list() {
    let home = TestHome::set_up().await;
    let bread = home
        .alex_agent_uses("add_to_shopping_list", json!({"name": "Bread"}))
        .await
        .json();
    home.alex_agent_uses("add_to_shopping_list", json!({"name": "Bananas"}))
        .await;

    let taken_off = home
        .alex_agent_uses(
            "remove_from_shopping_list",
            json!({"entry_id": bread["id"]}),
        )
        .await
        .json();
    let list = home
        .alex_agent_uses("list_shopping", json!({}))
        .await
        .json();

    assert_eq!(
        (taken_off["cleared"].clone(), names_of(&list)),
        (json!(1), vec!["Bananas".to_string()])
    );
}

#[tokio::test]
async fn an_agent_can_clear_one_shopping_section_and_undo_it() {
    let home = TestHome::set_up().await;
    home.alex_agent_uses("add_to_shopping_list", json!({"name": "Bread"}))
        .await;
    home.alex_agent_uses(
        "add_to_shopping_list",
        json!({"name": "Rice", "section": "meal_prep"}),
    )
    .await;

    let cleared = home
        .alex_agent_uses("clear_shopping_list", json!({"section": "everyday"}))
        .await
        .json();
    let left = home
        .alex_agent_uses("list_shopping", json!({}))
        .await
        .json();
    undo_all(&home, &cleared).await;
    let restored = home
        .alex_agent_uses("list_shopping", json!({}))
        .await
        .json();

    assert_eq!(
        (names_of(&left), names_of(&restored).len()),
        (vec!["Rice".to_string()], 2)
    );
}

#[tokio::test]
async fn an_agent_can_change_a_chore_then_delete_it() {
    let home = TestHome::set_up().await;
    let chore = home
        .alex_agent_uses("add_chore", json!({"title": "Bins"}))
        .await
        .json();

    let changed = home
        .alex_agent_uses(
            "change_chore",
            json!({"chore_id": chore["id"], "title": "Take the bins out"}),
        )
        .await
        .json();
    home.alex_agent_uses("remove_chore", json!({"chore_id": chore["id"]}))
        .await;
    let chores = home.alex_agent_uses("list_chores", json!({})).await.json();

    assert_eq!(
        (changed["title"].clone(), chores),
        (json!("Take the bins out"), json!([]))
    );
}

#[tokio::test]
async fn an_agent_can_rename_delete_and_bring_back_a_trip() {
    let home = TestHome::set_up().await;
    let trip_id = home.alex_starts_byron().await;
    home.alex_agent_uses(
        "change_trip",
        json!({"trip_id": trip_id, "name": "Byron, take two"}),
    )
    .await;

    let deleted = home
        .alex_agent_uses("delete_trip", json!({"trip_id": trip_id}))
        .await
        .json();
    let trips_after_deleting = home.alex_agent_uses("list_trips", json!({})).await.json();
    undo_all(&home, &deleted).await;
    let trips = home.alex_agent_uses("list_trips", json!({})).await.json();

    assert_eq!(
        (trips_after_deleting, names_of(&trips)),
        (json!([]), vec!["Byron, take two".to_string()])
    );
}

#[tokio::test]
async fn an_agent_can_cancel_a_meal_plan_and_undo_it() {
    let home = TestHome::set_up().await;
    let plan = home
        .plans_the_week(week_of(80.0, vec![chicken_stir_fry()]))
        .await;

    let cancelled = home
        .alex_agent_uses("cancel_meal_plan", json!({"plan_id": plan["id"]}))
        .await
        .json();
    let plans_after_cancelling = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();
    undo_all(&home, &cancelled).await;
    let plans = home
        .alex_agent_uses("read_meal_plans", json!({}))
        .await
        .json();

    assert_eq!(
        (plans_after_cancelling, plans[0]["id"].clone()),
        (json!([]), plan["id"].clone())
    );
}

#[tokio::test]
async fn an_agent_can_clear_notes_from_agents_and_undo_it() {
    let home = TestHome::set_up().await;
    for transcript in ["Bins on Tuesdays", "We bought eggs"] {
        home.alex_agent_uses("post_conversation_note", json!({"transcript": transcript}))
            .await;
    }

    let cleared = home
        .alex_agent_uses("clear_agent_notes", json!({}))
        .await
        .json();
    let inbox_after_clearing = home.alex_agent_uses("read_inbox", json!({})).await.json();
    undo_all(&home, &cleared).await;
    let inbox = home.alex_agent_uses("read_inbox", json!({})).await.json();

    assert_eq!(
        (
            cleared["cleared"].clone(),
            inbox_after_clearing,
            inbox.as_array().map(Vec::len)
        ),
        (json!(2), json!([]), Some(2))
    );
}

#[tokio::test]
async fn an_agent_can_clear_just_one_note() {
    let home = TestHome::set_up().await;
    for transcript in ["Bins on Tuesdays", "We bought eggs"] {
        home.alex_agent_uses("post_conversation_note", json!({"transcript": transcript}))
            .await;
    }
    let inbox = home.alex_agent_uses("read_inbox", json!({})).await.json();

    home.alex_agent_uses("clear_agent_notes", json!({"note_id": inbox[0]["id"]}))
        .await;
    let left = home.alex_agent_uses("read_inbox", json!({})).await.json();

    assert_eq!(left[0]["transcript"], inbox[1]["transcript"]);
}
