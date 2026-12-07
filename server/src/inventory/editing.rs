use super::model::{Item, ItemView, Place};
use super::requests::ItemChanges;
use crate::activity::model::ChangeReceipt;
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::records::RecordKind;

impl Household {
    pub async fn change_item(
        &self,
        actor: &Actor,
        item_id: &str,
        changes: ItemChanges,
    ) -> HouseholdResult<ItemView> {
        let item = with_changes(self.item(item_id).await?, changes)?;
        self.store_item(actor, &item, format!("Changed {}", item.name))
            .await?;
        let held = self.held_stock().await?;
        Ok(self.view_held(item, &held))
    }

    pub async fn clear_place(&self, actor: &Actor, place: Place) -> HouseholdResult<ChangeReceipt> {
        let here = self
            .every_item()
            .await?
            .into_iter()
            .filter(|item| item.place == place);
        let mut change_ids = Vec::new();
        for item in here {
            change_ids.push(self.take_out(actor, &item).await?);
        }
        Ok(ChangeReceipt::of(change_ids))
    }

    pub(crate) async fn take_out(&self, actor: &Actor, item: &Item) -> HouseholdResult<String> {
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::Item,
                record_id: &item.id,
                summary: format!("Removed {}", item.name),
            },
        )
        .await
    }
}

fn with_changes(mut item: Item, changes: ItemChanges) -> HouseholdResult<Item> {
    if let Some(name) = changes.name {
        item.name = required_text(&name, "Give the item a name")?;
    }
    if let Some(Some(low_at)) = changes.low_at
        && low_at < 0.0
    {
        return invalid("Warn when it drops to 0 or more.");
    }
    item.place = changes.place.unwrap_or(item.place);
    item.unit = changes
        .unit
        .map_or(item.unit, |unit| unit.trim().to_string());
    item.use_by = changes.use_by.unwrap_or(item.use_by);
    item.low_at = changes.low_at.unwrap_or(item.low_at);
    Ok(item)
}
