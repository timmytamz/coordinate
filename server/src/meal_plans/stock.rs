use std::collections::HashMap;

use super::coverage::StockLine;
use super::model::MealPlan;
use crate::inventory::model::Item;

pub fn saved_amounts(plans: &[MealPlan]) -> HashMap<String, f64> {
    let mut saved = HashMap::new();
    for plan in plans {
        for (meal, ingredient) in plan.ingredients() {
            if meal.cooked_at.is_some() {
                continue;
            }
            for share in &ingredient.saved {
                *saved.entry(share.item_id.clone()).or_insert(0.0) += share.quantity.unwrap_or(0.0);
            }
        }
    }
    saved
}

pub fn stock_lines(items: &[Item], plans: &[MealPlan]) -> Vec<StockLine> {
    let saved = saved_amounts(plans);
    items
        .iter()
        .map(|item| StockLine {
            item_id: item.id.clone(),
            name: item.name.clone(),
            quantity: item.quantity,
            unit: item.unit.clone(),
            saved: saved.get(&item.id).copied().unwrap_or(0.0),
        })
        .collect()
}
