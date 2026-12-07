mod support;

use serde_json::json;
use support::*;

const SHOPPING_WITHOUT_AN_AMOUNT: &str = r#"
INSERT INTO shopping VALUES ('coffee-id', '{"id":"coffee-id","name":"Coffee","added_by":"alex-id","bought_at":null}');
"#;

const LEMONS_SAVED_WITHOUT_AN_AMOUNT: &str = r#"
INSERT INTO items VALUES ('lemon-id', '{"id":"lemon-id","name":"Lemon","place":"fridge","quantity":3.0,"unit":"","use_by":null,"low_at":null,"added_by":"alex-id","reservations":[{"id":"tart-id","member_id":"sam-id","purpose":"lemon tart","quantity":1.0,"needed_by":null,"reserved_at":"2026-12-04T10:00:00"},{"id":"drink-id","member_id":"alex-id","purpose":"a drink","quantity":null,"needed_by":null,"reserved_at":"2026-12-04T11:00:00"}]}');
"#;

#[tokio::test]
async fn shopping_from_before_amounts_were_needed_shows_one() {
    let (app, _folder) = app_on_home_from_version_0_1_with(SHOPPING_WITHOUT_AN_AMOUNT).await;

    let shopping = send(&app, "GET", "/api/shopping", Some(ALEX_OLD_KEY), None).await;

    assert_eq!(shopping.body[0]["quantity"], json!(1.0));
}

#[tokio::test]
async fn a_saving_from_before_without_an_amount_keeps_everything_that_was_free() {
    let (app, _folder) = app_on_home_from_version_0_1_with(LEMONS_SAVED_WITHOUT_AN_AMOUNT).await;

    let items = send(&app, "GET", "/api/items", Some(ALEX_OLD_KEY), None).await;
    let lemon = items
        .body
        .as_array()
        .into_iter()
        .flatten()
        .find(|item| item["name"] == json!("Lemon"))
        .cloned()
        .expect("lemon");
    let drink = lemon["reservations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|saving| saving["purpose"] == json!("a drink"))
        .cloned()
        .expect("drink saving");

    assert_eq!(
        (drink["quantity"].clone(), lemon["free"].clone()),
        (json!(2.0), json!(0.0))
    );
}
