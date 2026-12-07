use std::collections::HashMap;

use chrono::NaiveDate;

use super::model::{Claim, ClaimSource};
use crate::inventory::model::Item;
use crate::meal_plans::model::MealPlan;

pub fn has_lapsed(needed_by: &Option<NaiveDate>, today: NaiveDate) -> bool {
    needed_by.is_some_and(|day| day < today)
}

pub fn active_claims(items: &[Item], plans: &[MealPlan], today: NaiveDate) -> Vec<Claim> {
    let still_needed = |day: Option<NaiveDate>| !has_lapsed(&day, today);
    let from_people = items.iter().flat_map(|item| {
        item.reservations.iter().map(|reservation| Claim {
            item_id: item.id.clone(),
            member_id: reservation.member_id.clone(),
            purpose: reservation.purpose.clone(),
            day: reservation.needed_by,
            quantity: Some(reservation.quantity),
            source: ClaimSource::Reservation {
                reservation_id: reservation.id.clone(),
            },
        })
    });
    let from_meal_plans = plans.iter().flat_map(|plan| {
        plan.ingredients()
            .filter(|(meal, _)| meal.cooked_at.is_none())
            .flat_map(move |(meal, ingredient)| {
                ingredient.saved.iter().map(move |share| Claim {
                    item_id: share.item_id.clone(),
                    member_id: plan.planned_by.clone(),
                    purpose: meal.dish.clone(),
                    day: Some(meal.day),
                    quantity: share.quantity,
                    source: ClaimSource::MealPlan {
                        plan_id: plan.id.clone(),
                    },
                })
            })
    });
    from_meal_plans
        .chain(from_people)
        .filter(|claim| still_needed(claim.day))
        .collect()
}

pub fn claims_by_item(claims: Vec<Claim>) -> HashMap<String, Vec<Claim>> {
    let mut grouped: HashMap<String, Vec<Claim>> = HashMap::new();
    for claim in claims {
        grouped
            .entry(claim.item_id.clone())
            .or_default()
            .push(claim);
    }
    grouped
}

pub fn known_amount_held(claims: &[Claim]) -> f64 {
    claims.iter().filter_map(|claim| claim.quantity).sum()
}
