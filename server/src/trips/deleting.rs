use super::store::{load_trip, lock_everyone_out};
use crate::activity::model::ChangeReceipt;
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::RecordKind;
use crate::platform::rows::stored_time;

impl Household {
    pub async fn delete_trip(
        &self,
        actor: &Actor,
        trip_id: &str,
    ) -> HouseholdResult<ChangeReceipt> {
        let stored = load_trip(&*self.database.lock().await, trip_id)
            .await?
            .filter(|stored| stored.household_id == self.id)
            .ok_or_else(|| HouseholdError::NotFound("That trip".into()))?;
        let locked_at = stored_time(self.clock.now());
        lock_everyone_out(&*self.database.lock().await, trip_id, &locked_at).await?;
        let change_id = self
            .delete_tracked(
                actor,
                TrackedRecord {
                    record_kind: RecordKind::Trip,
                    record_id: trip_id,
                    summary: format!("Deleted the trip: {}", stored.trip.name),
                },
            )
            .await?;
        Ok(ChangeReceipt::of(vec![change_id]))
    }
}
