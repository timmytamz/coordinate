use std::collections::HashMap;

use super::amounts::describe;
use super::model::{Ingredient, Meal, MealPlan, Recipe};
use super::money::{cents_of, dollars_from_cents, total_of};
use super::views::{
    FromHomeView, IngredientStatus, IngredientView, MealPlanView, MealView, RecipeView, ToBuyView,
};
use crate::inventory::model::Item;
use crate::shopping::model::ShoppingEntry;

pub struct Pantry<'stock> {
    pub items: HashMap<&'stock str, &'stock Item>,
    pub entries: HashMap<&'stock str, &'stock ShoppingEntry>,
}

impl<'stock> Pantry<'stock> {
    pub fn new(items: &'stock [Item], entries: &'stock [ShoppingEntry]) -> Pantry<'stock> {
        Pantry {
            items: items.iter().map(|item| (item.id.as_str(), item)).collect(),
            entries: entries
                .iter()
                .map(|entry| (entry.id.as_str(), entry))
                .collect(),
        }
    }
}

pub fn weekday(meal: &Meal) -> String {
    meal.day.format("%a").to_string()
}

pub fn build_view(plan: &MealPlan, pantry: &Pantry) -> MealPlanView {
    let to_buy = to_buy_views(plan, pantry);
    let estimated_spend = total_of(to_buy.iter().filter_map(|entry| entry.estimated_cost));
    let from_home = from_home_views(plan, pantry);
    MealPlanView {
        id: plan.id.clone(),
        title: plan.title.clone(),
        starts_on: plan.meals.first().map(|meal| meal.day),
        ends_on: plan.meals.last().map(|meal| meal.day),
        budget: plan.budget,
        estimated_spend,
        budget_left: plan
            .budget
            .map(|budget| dollars_from_cents(cents_of(budget) - cents_of(estimated_spend))),
        unpriced_count: to_buy
            .iter()
            .filter(|entry| entry.estimated_cost.is_none())
            .count(),
        from_home_count: from_home.len(),
        to_buy_count: to_buy.iter().filter(|entry| !entry.bought).count(),
        meals: plan
            .meals
            .iter()
            .map(|meal| meal_view(meal, pantry))
            .collect(),
        to_buy,
        from_home,
    }
}

fn meal_view(meal: &Meal, pantry: &Pantry) -> MealView {
    MealView {
        id: meal.id.clone(),
        day: meal.day,
        weekday: weekday(meal),
        dish: meal.dish.clone(),
        cooked: meal.cooked_at.is_some(),
        ingredients: meal
            .ingredients
            .iter()
            .map(|ingredient| IngredientView {
                name: ingredient.name.clone(),
                amount: ingredient
                    .quantity
                    .map(|quantity| describe(quantity, &ingredient.unit)),
                status: status_of(ingredient, meal.cooked_at.is_some(), pantry),
                place: ingredient
                    .saved
                    .first()
                    .and_then(|share| pantry.items.get(share.item_id.as_str()))
                    .map(|item| item.place),
            })
            .collect(),
        recipe: meal.recipe.as_ref().map(recipe_view),
    }
}

fn recipe_view(recipe: &Recipe) -> RecipeView {
    let timed: Vec<u32> = recipe
        .steps
        .iter()
        .filter_map(|step| step.minutes)
        .collect();
    RecipeView {
        serves: recipe.serves,
        steps: recipe.steps.clone(),
        total_minutes: (!timed.is_empty()).then(|| timed.iter().sum()),
    }
}

fn status_of(ingredient: &Ingredient, is_cooked: bool, pantry: &Pantry) -> IngredientStatus {
    if ingredient.is_amount_unclear {
        return IngredientStatus::AmountUnclear;
    }
    let waiting_to_buy = ingredient.to_buy.as_ref().map(|bought_for| {
        pantry
            .entries
            .get(bought_for.entry_id.as_str())
            .is_some_and(|entry| entry.bought_at.is_none())
    });
    if waiting_to_buy == Some(true) {
        return IngredientStatus::ToBuy;
    }
    let still_at_home = ingredient.saved.iter().all(|share| {
        pantry
            .items
            .get(share.item_id.as_str())
            .is_some_and(|item| {
                item.quantity > 0.0 && item.quantity >= share.quantity.unwrap_or(0.0)
            })
    });
    match (is_cooked || still_at_home, ingredient.saved.is_empty()) {
        (true, false) => IngredientStatus::FromHome,
        _ => IngredientStatus::MissingNow,
    }
}

fn to_buy_views(plan: &MealPlan, pantry: &Pantry) -> Vec<ToBuyView> {
    let mut views: Vec<ToBuyView> = Vec::new();
    for (meal, ingredient) in plan.ingredients() {
        let Some(entry) = ingredient
            .to_buy
            .as_ref()
            .and_then(|bought_for| pantry.entries.get(bought_for.entry_id.as_str()))
        else {
            continue;
        };
        match views.iter_mut().find(|view| view.id == entry.id) {
            Some(view) => add_day(&mut view.for_days, weekday(meal)),
            None => views.push(ToBuyView {
                id: entry.id.clone(),
                name: entry.name.clone(),
                amount: entry
                    .quantity
                    .map(|quantity| describe(quantity, &entry.unit)),
                estimated_cost: entry.estimated_cost,
                bought: entry.bought_at.is_some(),
                sent_to: entry.sent_to.clone(),
                for_days: vec![weekday(meal)],
            }),
        }
    }
    views
}

fn from_home_views(plan: &MealPlan, pantry: &Pantry) -> Vec<FromHomeView> {
    let mut views: Vec<(FromHomeView, Option<f64>)> = Vec::new();
    for (meal, ingredient) in plan.ingredients() {
        for share in &ingredient.saved {
            let Some(item) = pantry.items.get(share.item_id.as_str()) else {
                continue;
            };
            match views.iter_mut().find(|(view, _)| view.item_id == item.id) {
                Some((view, total)) => {
                    add_day(&mut view.for_days, weekday(meal));
                    *total = total.zip(share.quantity).map(|(sum, more)| sum + more);
                }
                None => views.push((
                    FromHomeView {
                        item_id: item.id.clone(),
                        name: item.name.clone(),
                        amount: None,
                        place: item.place,
                        for_days: vec![weekday(meal)],
                    },
                    share.quantity,
                )),
            }
        }
    }
    views
        .into_iter()
        .map(|(view, total)| {
            let unit = pantry.items[view.item_id.as_str()].unit.clone();
            FromHomeView {
                amount: total.map(|quantity| describe(quantity, &unit)),
                ..view
            }
        })
        .collect()
}

fn add_day(days: &mut Vec<String>, day: String) {
    if !days.contains(&day) {
        days.push(day);
    }
}
