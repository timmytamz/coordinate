use super::model::MealPlan;
use super::view_building::{Pantry, build_view};
use super::views::MealPlanView;
use crate::activity::model::ChangeReceipt;
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::{RecordKind, load, load_all};

impl Household {
    pub async fn every_meal_plan(&self) -> HouseholdResult<Vec<MealPlan>> {
        load_all(&*self.database.lock().await, &self.id, RecordKind::MealPlan).await
    }

    pub async fn meal_plans(&self) -> HouseholdResult<Vec<MealPlanView>> {
        let today = self.clock.now().date();
        let items = self.every_item().await?;
        let entries = self.every_shopping_entry().await?;
        let pantry = Pantry::new(&items, &entries);
        let mut views: Vec<MealPlanView> = self
            .every_meal_plan()
            .await?
            .iter()
            .map(|plan| build_view(plan, &pantry))
            .filter(|view| view.ends_on.is_none_or(|last_day| last_day >= today))
            .collect();
        views.sort_by_key(|view| view.starts_on);
        Ok(views)
    }

    pub async fn meal_plan_view(&self, plan: &MealPlan) -> HouseholdResult<MealPlanView> {
        let items = self.every_item().await?;
        let entries = self.every_shopping_entry().await?;
        Ok(build_view(plan, &Pantry::new(&items, &entries)))
    }

    pub async fn meal_plan(&self, plan_id: &str) -> HouseholdResult<MealPlan> {
        load(
            &*self.database.lock().await,
            &self.id,
            RecordKind::MealPlan,
            plan_id,
        )
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That meal plan".into()))
    }

    pub(crate) async fn store_meal_plan(
        &self,
        actor: &Actor,
        plan: &MealPlan,
        summary: String,
    ) -> HouseholdResult<()> {
        self.save_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::MealPlan,
                record_id: &plan.id,
                summary,
            },
            plan,
        )
        .await
    }

    pub async fn cancel_meal_plan(
        &self,
        actor: &Actor,
        plan_id: &str,
    ) -> HouseholdResult<ChangeReceipt> {
        let plan = self.meal_plan(plan_id).await?;
        let needed_elsewhere: Vec<String> = self
            .every_meal_plan()
            .await?
            .iter()
            .filter(|other| other.id != plan_id)
            .flat_map(|other| {
                other
                    .ingredients()
                    .filter_map(|(_, ingredient)| ingredient.to_buy.clone())
                    .collect::<Vec<_>>()
            })
            .map(|bought_for| bought_for.entry_id)
            .collect();
        let unbought_for_plan = self.shopping_list().await?.into_iter().filter(|entry| {
            entry.meal_plan_id.as_deref() == Some(plan_id) && !needed_elsewhere.contains(&entry.id)
        });
        let mut change_ids = Vec::new();
        for entry in unbought_for_plan {
            let change_id = self
                .delete_tracked(
                    actor,
                    TrackedRecord {
                        record_kind: RecordKind::ShoppingEntry,
                        record_id: &entry.id,
                        summary: format!("Took {} off the shopping list", entry.name),
                    },
                )
                .await?;
            change_ids.push(change_id);
        }
        let plan_change_id = self
            .delete_tracked(
                actor,
                TrackedRecord {
                    record_kind: RecordKind::MealPlan,
                    record_id: plan_id,
                    summary: format!("Cancelled the meal plan: {}", plan.title),
                },
            )
            .await?;
        change_ids.push(plan_change_id);
        Ok(ChangeReceipt::of(change_ids))
    }
}
