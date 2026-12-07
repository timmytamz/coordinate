use super::aisle_sorting::{in_store_order, placed_in_aisle, remembered_aisles};
use super::model::{ShoppingDetails, ShoppingDraft, ShoppingEntry, ShoppingSection};
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::meal_plans::amounts::required_amount;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::records::{RecordKind, load, load_all};

impl Household {
    pub async fn shopping_list(&self) -> HouseholdResult<Vec<ShoppingEntry>> {
        let every_entry = self.every_shopping_entry().await?;
        let remembered = remembered_aisles(&every_entry);
        Ok(every_entry
            .into_iter()
            .filter(|entry| entry.bought_at.is_none())
            .map(|entry| placed_in_aisle(entry, &remembered))
            .collect())
    }

    pub async fn every_shopping_entry(&self) -> HouseholdResult<Vec<ShoppingEntry>> {
        load_all(
            &*self.database.lock().await,
            &self.id,
            RecordKind::ShoppingEntry,
        )
        .await
    }

    pub async fn shopping_in(
        &self,
        section: Option<ShoppingSection>,
    ) -> HouseholdResult<Vec<ShoppingEntry>> {
        let entries = self.shopping_list().await?;
        Ok(in_store_order(
            entries
                .into_iter()
                .filter(|entry| section.is_none_or(|wanted| entry.section == wanted))
                .collect(),
        ))
    }

    pub async fn add_to_shopping_list(
        &self,
        actor: &Actor,
        draft: ShoppingDraft,
    ) -> HouseholdResult<ShoppingEntry> {
        self.add_detailed_shopping(actor, draft, ShoppingDetails::default())
            .await
    }

    pub async fn add_detailed_shopping(
        &self,
        actor: &Actor,
        draft: ShoppingDraft,
        details: ShoppingDetails,
    ) -> HouseholdResult<ShoppingEntry> {
        let entry = ShoppingEntry {
            id: new_id(),
            name: required_text(&draft.name, "Say what to buy")?,
            added_by: actor.member.id.clone(),
            bought_at: None,
            section: draft.section,
            quantity: required_amount(draft.quantity)?,
            unit: draft.unit.trim().to_string(),
            estimated_cost: details.estimated_cost,
            meal_plan_id: details.meal_plan_id,
            place_when_bought: details.place_when_bought,
            sent_to: None,
            sent_at: None,
            aisle: draft.aisle,
            aisle_chosen: draft.aisle.is_some(),
        };
        let summary = format!("Shopping list: {}", entry.name);
        self.store_shopping_entry(actor, &entry, summary).await?;
        self.placed_in_its_aisle(entry).await
    }

    pub async fn mark_bought(
        &self,
        actor: &Actor,
        entry_id: &str,
    ) -> HouseholdResult<ShoppingEntry> {
        let mut entry = self.shopping_entry(entry_id).await?;
        if entry.bought_at.is_some() {
            return Ok(entry);
        }
        entry.bought_at = Some(self.clock.now());
        let summary = format!("Bought {}", entry.name);
        self.store_shopping_entry(actor, &entry, summary).await?;
        if entry.meal_plan_id.is_some() {
            self.put_bought_food_away_for_its_meals(actor, &entry)
                .await?;
        }
        Ok(entry)
    }

    pub(crate) async fn shopping_entry(&self, entry_id: &str) -> HouseholdResult<ShoppingEntry> {
        load(
            &*self.database.lock().await,
            &self.id,
            RecordKind::ShoppingEntry,
            entry_id,
        )
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That shopping list entry".into()))
    }

    pub(crate) async fn store_shopping_entry(
        &self,
        actor: &Actor,
        entry: &ShoppingEntry,
        summary: String,
    ) -> HouseholdResult<()> {
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::ShoppingEntry,
                record_id: &entry.id,
                summary,
            },
            entry,
        )
        .await
    }
}
