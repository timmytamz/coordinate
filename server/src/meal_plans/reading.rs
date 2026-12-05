use std::collections::HashMap;

use super::amounts::describe;
use super::model::MealPlan;
use super::view_building::{Pantry, build_view};
use super::views::{MealPlanView, SavedFor};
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

    pub async fn cancel_meal_plan(&self, actor: &Actor, plan_id: &str) -> HouseholdResult<()> {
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
        for entry in unbought_for_plan {
            self.delete_tracked(
                actor,
                TrackedRecord {
                    record_kind: RecordKind::ShoppingEntry,
                    record_id: &entry.id,
                    summary: format!("Took {} off the shopping list", entry.name),
                },
            )
            .await?;
        }
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::MealPlan,
                record_id: plan_id,
                summary: format!("Cancelled the meal plan: {}", plan.title),
            },
        )
        .await
    }

    pub async fn saved_for_each_item(&self) -> HouseholdResult<HashMap<String, Vec<SavedFor>>> {
        let items: HashMap<String, String> = self
            .every_item()
            .await?
            .into_iter()
            .map(|item| (item.id, item.unit))
            .collect();
        let mut saved: HashMap<String, Vec<SavedFor>> = HashMap::new();
        for plan in self.every_meal_plan().await? {
            for (meal, ingredient) in plan.ingredients() {
                if meal.cooked_at.is_some() {
                    continue;
                }
                for share in &ingredient.saved {
                    let unit = items.get(&share.item_id).cloned().unwrap_or_default();
                    saved
                        .entry(share.item_id.clone())
                        .or_default()
                        .push(SavedFor {
                            day: meal.day,
                            dish: meal.dish.clone(),
                            amount: share.quantity.map(|quantity| describe(quantity, &unit)),
                        });
                }
            }
        }
        Ok(saved)
    }
}
