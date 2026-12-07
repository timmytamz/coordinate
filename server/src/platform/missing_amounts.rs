use libsql::{Connection, Row, params};
use serde_json::{Value, json};

use super::errors::HouseholdResult;
use super::rows::fetch_all;

const AMOUNT_WHEN_NOT_SAID: f64 = 1.0;
const SHOPPING_WITHOUT_AN_AMOUNT: &str = "UPDATE shopping SET body = json_set(body, '$.quantity', 1.0) WHERE json_type(body, '$.quantity') IS NULL OR json_type(body, '$.quantity') = 'null'";
const ITEMS_SAVED_WITHOUT_AN_AMOUNT: &str =
    "SELECT id, body FROM items WHERE body LIKE '%\"reservations\"%\"quantity\":null%'";

struct StoredItem {
    id: String,
    body: String,
}

fn stored_item_from_row(row: &Row) -> HouseholdResult<StoredItem> {
    Ok(StoredItem {
        id: row.get(0)?,
        body: row.get(1)?,
    })
}

pub async fn fill_in_missing_amounts(connection: &Connection) -> HouseholdResult<()> {
    connection.execute(SHOPPING_WITHOUT_AN_AMOUNT, ()).await?;
    let items = fetch_all(
        connection,
        ITEMS_SAVED_WITHOUT_AN_AMOUNT,
        (),
        stored_item_from_row,
    )
    .await?;
    for item in items {
        let Ok(mut body) = serde_json::from_str::<Value>(&item.body) else {
            continue;
        };
        save_whats_free_for_unsized_savings(&mut body);
        connection
            .execute(
                "UPDATE items SET body = ?1 WHERE id = ?2",
                params![body.to_string(), item.id],
            )
            .await?;
    }
    Ok(())
}

// why: before amounts were required, a saving with no amount held everything that was free.
fn save_whats_free_for_unsized_savings(item: &mut Value) {
    let on_hand = item["quantity"].as_f64().unwrap_or_default();
    let Some(savings) = item["reservations"].as_array_mut() else {
        return;
    };
    let already_saved: f64 = savings
        .iter()
        .filter_map(|saving| saving["quantity"].as_f64())
        .sum();
    let free = on_hand - already_saved;
    let held = if free > 0.0 {
        free
    } else {
        on_hand.max(AMOUNT_WHEN_NOT_SAID)
    };
    for saving in savings
        .iter_mut()
        .filter(|saving| saving["quantity"].is_null())
    {
        saving["quantity"] = json!(held);
    }
}
