use std::collections::HashMap;

use super::model::{MealPlan, SavedFromHome};
use super::views::MealPlanView;
use crate::household::Household;
use crate::inventory::model::Place;
use crate::inventory::requests::{AmountChange, ItemDraft};
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::shopping::model::ShoppingEntry;

const ONE: f64 = 1.0;

enum Direction {
    UseUp,
    PutBack,
}

impl Household {
    pub async fn mark_meal_cooked(
        &self,
        actor: &Actor,
        plan_id: &str,
        meal_id: &str,
    ) -> HouseholdResult<MealPlanView> {
        self.change_cooked(actor, plan_id, meal_id, Direction::UseUp)
            .await
    }

    pub async fn mark_meal_not_cooked(
        &self,
        actor: &Actor,
        plan_id: &str,
        meal_id: &str,
    ) -> HouseholdResult<MealPlanView> {
        self.change_cooked(actor, plan_id, meal_id, Direction::PutBack)
            .await
    }

    async fn change_cooked(
        &self,
        actor: &Actor,
        plan_id: &str,
        meal_id: &str,
        direction: Direction,
    ) -> HouseholdResult<MealPlanView> {
        let mut plan = self.meal_plan(plan_id).await?;
        let now = self.clock.now();
        let meal = plan
            .meal_mut(meal_id)
            .ok_or_else(|| HouseholdError::NotFound("That dish".into()))?;
        let summary = match (&direction, meal.cooked_at.is_some()) {
            (Direction::UseUp, false) => format!("Cooked {}", meal.dish),
            (Direction::PutBack, true) => format!("Not cooked yet: {}", meal.dish),
            (Direction::UseUp, true) => {
                return Err(HouseholdError::Conflict(format!(
                    "{} is already cooked",
                    meal.dish
                )));
            }
            (Direction::PutBack, false) => {
                return Err(HouseholdError::Conflict(format!(
                    "{} isn't cooked yet",
                    meal.dish
                )));
            }
        };
        meal.cooked_at = matches!(direction, Direction::UseUp).then_some(now);
        let amounts_at_home: HashMap<String, f64> = self
            .every_item()
            .await?
            .into_iter()
            .map(|item| (item.id, item.quantity))
            .collect();
        let shares = meal
            .ingredients
            .iter_mut()
            .flat_map(|ingredient| ingredient.saved.iter_mut());
        let mut changes = Vec::new();
        for share in shares {
            let Some(at_home) = amounts_at_home.get(&share.item_id) else {
                continue;
            };
            if let Some(change) = change_for(share, *at_home, &direction) {
                changes.push((share.item_id.clone(), change));
            }
        }
        for (item_id, change) in changes {
            self.adjust_item(actor, &item_id, AmountChange { change })
                .await?;
        }
        self.store_meal_plan(actor, &plan, summary).await?;
        self.meal_plan_view(&plan).await
    }

    pub(crate) async fn put_bought_food_away_for_its_meals(
        &self,
        actor: &Actor,
        entry: &ShoppingEntry,
    ) -> HouseholdResult<()> {
        let Some(plan_id) = entry.meal_plan_id.as_deref() else {
            return Ok(());
        };
        let Ok(mut plan) = self.meal_plan(plan_id).await else {
            return Ok(());
        };
        let item = self
            .add_item(
                actor,
                ItemDraft {
                    name: entry.name.clone(),
                    place: entry.place_when_bought.unwrap_or(Place::Fridge),
                    quantity: entry.quantity.unwrap_or(ONE),
                    unit: entry.unit.clone(),
                    use_by: None,
                    low_at: None,
                },
            )
            .await?;
        save_bought_item(&mut plan, &entry.id, &item.item.id);
        let summary = format!("{} is home, saved for its dishes", entry.name);
        self.store_meal_plan(actor, &plan, summary).await
    }
}

fn change_for(share: &mut SavedFromHome, at_home: f64, direction: &Direction) -> Option<f64> {
    let quantity = share.quantity?;
    match direction {
        Direction::UseUp => {
            let used = quantity.min(at_home.max(0.0));
            share.used_when_cooked = Some(used);
            Some(-used)
        }
        Direction::PutBack => share.used_when_cooked.take().or(Some(quantity)),
    }
}

fn save_bought_item(plan: &mut MealPlan, entry_id: &str, item_id: &str) {
    let ingredients = plan
        .meals
        .iter_mut()
        .flat_map(|meal| meal.ingredients.iter_mut());
    for ingredient in ingredients {
        if let Some(bought_for) = ingredient
            .to_buy
            .as_ref()
            .filter(|to_buy| to_buy.entry_id == entry_id)
        {
            let quantity = bought_for.quantity;
            ingredient
                .saved
                .push(SavedFromHome::new(item_id.to_string(), quantity));
        }
    }
}
