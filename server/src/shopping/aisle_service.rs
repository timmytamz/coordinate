use super::aisle_sorting::{grouped_by_aisle, placed_in_aisle, remembered_aisles};
use super::model::{AisleChange, ShoppingByAisle, ShoppingEntry, ShoppingSection};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

impl Household {
    pub async fn shopping_by_aisle(
        &self,
        section: Option<ShoppingSection>,
    ) -> HouseholdResult<ShoppingByAisle> {
        Ok(ShoppingByAisle {
            aisles: grouped_by_aisle(self.shopping_in(section).await?),
        })
    }

    pub async fn set_shopping_aisle(
        &self,
        actor: &Actor,
        entry_id: &str,
        change: AisleChange,
    ) -> HouseholdResult<ShoppingEntry> {
        let mut entry = self.shopping_entry(entry_id).await?;
        if entry.bought_at.is_some() {
            return Err(HouseholdError::NotFound("That shopping list entry".into()));
        }
        entry.aisle = Some(change.aisle);
        entry.aisle_chosen = true;
        let summary = format!("Moved {} to {}", entry.name, change.aisle.name());
        self.store_shopping_entry(actor, &entry, summary).await?;
        Ok(entry)
    }

    pub(crate) async fn placed_in_its_aisle(
        &self,
        entry: ShoppingEntry,
    ) -> HouseholdResult<ShoppingEntry> {
        let remembered = remembered_aisles(&self.every_shopping_entry().await?);
        Ok(placed_in_aisle(entry, &remembered))
    }
}
