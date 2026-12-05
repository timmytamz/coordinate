use chrono::Duration;
use libsql::Connection;

use super::model::{SecurityActivity, SecurityEvent};
use super::store::{activity_since, forget_activity_before, insert_activity};
use crate::accounts::model::Account;
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;

pub const SECURITY_ACTIVITY_KEPT_FOR: Duration = Duration::days(30);

fn stored_event(event: SecurityEvent) -> String {
    serde_json::to_value(event)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

impl Coordinate {
    pub(crate) async fn note_security_event(
        &self,
        connection: &Connection,
        account_id: &str,
        event: SecurityEvent,
        device: &str,
    ) -> HouseholdResult<()> {
        let now = self.clock.now();
        forget_activity_before(connection, now - SECURITY_ACTIVITY_KEPT_FOR).await?;
        insert_activity(connection, account_id, &stored_event(event), device, now).await
    }

    pub async fn security_activity(
        &self,
        account: &Account,
    ) -> HouseholdResult<Vec<SecurityActivity>> {
        let cut_off = self.clock.now() - SECURITY_ACTIVITY_KEPT_FOR;
        activity_since(&*self.database.lock().await, &account.id, cut_off).await
    }
}
