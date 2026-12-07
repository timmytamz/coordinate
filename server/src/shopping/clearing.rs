use super::model::{ShoppingEntry, ShoppingSection};
use crate::activity::model::ChangeReceipt;
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::RecordKind;

impl Household {
    pub async fn remove_from_shopping_list(
        &self,
        actor: &Actor,
        entry_id: &str,
    ) -> HouseholdResult<ChangeReceipt> {
        let entry = self
            .shopping_list()
            .await?
            .into_iter()
            .find(|entry| entry.id == entry_id)
            .ok_or_else(|| HouseholdError::NotFound("That shopping list entry".into()))?;
        Ok(ChangeReceipt::of(vec![
            self.take_off_list(actor, &entry).await?,
        ]))
    }

    pub async fn clear_shopping_list(
        &self,
        actor: &Actor,
        section: Option<ShoppingSection>,
    ) -> HouseholdResult<ChangeReceipt> {
        let mut change_ids = Vec::new();
        for entry in self.shopping_in(section).await? {
            change_ids.push(self.take_off_list(actor, &entry).await?);
        }
        Ok(ChangeReceipt::of(change_ids))
    }

    async fn take_off_list(&self, actor: &Actor, entry: &ShoppingEntry) -> HouseholdResult<String> {
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::ShoppingEntry,
                record_id: &entry.id,
                summary: format!("Took {} off the shopping list", entry.name),
            },
        )
        .await
    }
}
