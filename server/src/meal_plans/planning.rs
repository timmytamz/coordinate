use chrono::NaiveDate;

use super::amounts::{buyable, checked_amount, convert, rounded, unit_kind};
use super::coverage::{Cover, Need, StockLine, cover};
use super::model::{BoughtFor, Ingredient, Meal, MealPlan, SavedFromHome};
use super::money::checked_price;
use super::names::is_same_food;
use super::requests::{MealDraft, MealPlanDraft, NeedDraft};
use super::views::MealPlanView;
use crate::household::Household;
use crate::inventory::model::Place;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;
use crate::shopping::model::{ShoppingEntry, ShoppingSection};

const DEFAULT_TITLE: &str = "Meal plan";

pub struct Shortfall {
    pub quantity: Option<f64>,
}

pub struct ShoppingPlanner {
    pub list: Vec<ShoppingEntry>,
    pub new_entries: Vec<ShoppingEntry>,
}

impl ShoppingPlanner {
    pub fn entry_for(&mut self, need: &NeedDraft, short_by: Shortfall, plan_id: &str) -> BoughtFor {
        if let Some(entry) = self.new_entries.iter_mut().find(|entry| {
            is_same_food(&entry.name, &need.name) && unit_kind(&entry.unit) == unit_kind(&need.unit)
        }) {
            entry.quantity = entry.quantity.zip(short_by.quantity).map(|(sum, more)| {
                rounded(sum + convert(more, &need.unit, &entry.unit).unwrap_or(more))
            });
            entry.estimated_cost = match (entry.estimated_cost, need.estimated_cost) {
                (Some(sum), Some(more)) => Some(super::money::total_of([sum, more].into_iter())),
                (sum, more) => sum.or(more),
            };
            return BoughtFor {
                entry_id: entry.id.clone(),
                quantity: short_by.quantity,
            };
        }
        if let Some(entry) = self
            .list
            .iter()
            .find(|entry| is_same_food(&entry.name, &need.name))
        {
            return BoughtFor {
                entry_id: entry.id.clone(),
                quantity: short_by.quantity,
            };
        }
        let entry = ShoppingEntry {
            id: new_id(),
            name: need.name.trim().to_string(),
            added_by: String::new(),
            bought_at: None,
            quantity: short_by.quantity,
            unit: need.unit.trim().to_string(),
            estimated_cost: need.estimated_cost,
            meal_plan_id: Some(plan_id.to_string()),
            place_when_bought: need.place,
            sent_to: None,
            sent_at: None,
            section: ShoppingSection::MealPrep,
            aisle: None,
            aisle_chosen: false,
        };
        let bought_for = BoughtFor {
            entry_id: entry.id.clone(),
            quantity: short_by.quantity,
        };
        self.new_entries.push(entry);
        bought_for
    }
}

pub fn checked_meals(draft: &MealPlanDraft) -> HouseholdResult<Vec<(NaiveDate, &MealDraft)>> {
    if draft.meals.is_empty() {
        return invalid("Add at least one dish to plan");
    }
    let mut meals = Vec::with_capacity(draft.meals.len());
    for (index, meal) in draft.meals.iter().enumerate() {
        let number = index + 1;
        if meal.dish.trim().is_empty() {
            return invalid(format!("Give dish {number} a name"));
        }
        let Ok(day) = NaiveDate::parse_from_str(meal.day.trim(), "%Y-%m-%d") else {
            return invalid(format!(
                "Dish {number}: give the day as YYYY-MM-DD, like 2026-12-07"
            ));
        };
        for need in &meal.ingredients {
            if need.name.trim().is_empty() {
                return invalid(format!("Dish {number}: give every ingredient a name"));
            }
            checked_price(need.estimated_cost)?;
            checked_amount(need.quantity)
                .map_err(|problem| HouseholdError::Invalid(format!("Dish {number}: {problem}")))?;
        }
        meals.push((day, meal));
    }
    meals.sort_by_key(|(day, _)| *day);
    Ok(meals)
}

pub fn ingredient_from(
    need: &NeedDraft,
    stock: &mut [StockLine],
    planner: &mut ShoppingPlanner,
    plan_id: &str,
) -> Ingredient {
    let wanted = Need {
        name: need.name.clone(),
        quantity: need.quantity,
        unit: need.unit.clone(),
    };
    let mut ingredient = Ingredient {
        name: need.name.trim().to_string(),
        quantity: need.quantity,
        unit: need.unit.trim().to_string(),
        place: need.place.unwrap_or(Place::Fridge),
        saved: Vec::new(),
        to_buy: None,
        is_amount_unclear: false,
    };
    match cover(&wanted, stock) {
        Cover::AtHome { item_id, taken } => {
            ingredient.saved.push(SavedFromHome::new(item_id, taken))
        }
        Cover::AskFirst { .. } => {
            let short_by = Shortfall {
                quantity: need.quantity.map(|quantity| buyable(quantity, &need.unit)),
            };
            ingredient.to_buy = Some(planner.entry_for(need, short_by, plan_id));
        }
        Cover::AmountUnclear { item_id } => {
            ingredient.is_amount_unclear = true;
            ingredient.saved.push(SavedFromHome::new(item_id, None));
        }
        Cover::PartlyAtHome {
            item_id,
            taken,
            short_by,
        } => {
            ingredient
                .saved
                .push(SavedFromHome::new(item_id, Some(taken)));
            ingredient.to_buy = Some(planner.entry_for(
                need,
                Shortfall {
                    quantity: Some(short_by),
                },
                plan_id,
            ));
        }
        Cover::Missing { short_by } => {
            ingredient.to_buy =
                Some(planner.entry_for(need, Shortfall { quantity: short_by }, plan_id));
        }
    }
    ingredient
}

impl Household {
    pub async fn plan_meals(
        &self,
        actor: &Actor,
        draft: MealPlanDraft,
    ) -> HouseholdResult<MealPlanView> {
        let meals = checked_meals(&draft)?;
        let budget = checked_price(draft.budget)?;
        let mut stock = self.held_stock().await?.lines();
        let mut planner = ShoppingPlanner {
            list: self.shopping_list().await?,
            new_entries: Vec::new(),
        };
        let plan_id = new_id();
        let planned_meals = meals
            .into_iter()
            .map(|(day, meal)| Meal {
                id: new_id(),
                day,
                dish: meal.dish.trim().to_string(),
                ingredients: meal
                    .ingredients
                    .iter()
                    .map(|need| ingredient_from(need, &mut stock, &mut planner, &plan_id))
                    .collect(),
                recipe: meal.recipe.clone(),
                cooked_at: None,
            })
            .collect();
        let plan = MealPlan {
            id: plan_id,
            title: draft
                .title
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .unwrap_or(DEFAULT_TITLE)
                .to_string(),
            budget,
            meals: planned_meals,
            planned_by: actor.member.id.clone(),
        };
        for mut entry in planner.new_entries {
            entry.added_by = actor.member.id.clone();
            let summary = format!("Shopping list for meal prep: {}", entry.name);
            self.store_shopping_entry(actor, &entry, summary).await?;
        }
        let summary = format!("Planned {} dishes: {}", plan.meals.len(), plan.title);
        self.store_meal_plan(actor, &plan, summary).await?;
        self.meal_plan_view(&plan).await
    }
}
