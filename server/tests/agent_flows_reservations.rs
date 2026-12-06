mod support;

use serde_json::json;
use support::*;

#[tokio::test]
async fn an_agent_can_save_food_for_someone_so_nobody_else_is_promised_it() {
    let shared = SharedHome::with_alex_and_sam().await;
    shared.has(lemons(1.0)).await;

    let saved = shared.alex_saves(saving("Lemon", 1.0, LEMON_TART)).await;
    let listed = shared
        .sam_agent_uses("list_reservations", json!({}))
        .await
        .json();
    let sams_check = shared.sam_checks("Lemon", 0.5).await;
    shared
        .home
        .alex_agent_uses(
            "use_reservation",
            json!({"reservation_id": saved.field(&["saving", "id"])}),
        )
        .await;

    assert_eq!(
        (
            listed[0]["purpose"].clone(),
            sams_check["status"].clone(),
            shared.item_named("Lemon").await["quantity"].clone()
        ),
        (json!(LEMON_TART), json!("missing"), json!(0.0))
    );
}
