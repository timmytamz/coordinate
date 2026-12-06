use std::collections::HashMap;

use super::claims::{active_claims, claims_by_item};
use super::model::{Claim, ClaimSource};
use super::views::SavedFor;
use crate::household::Household;
use crate::inventory::model::Item;
use crate::meal_plans::amounts::describe;
use crate::meal_plans::coverage::StockLine;
use crate::platform::errors::HouseholdResult;

const SOMEONE: &str = "Someone";

pub struct HeldStock {
    pub items: Vec<Item>,
    pub claims: HashMap<String, Vec<Claim>>,
    pub names: HashMap<String, String>,
}

impl HeldStock {
    pub fn lines(&self) -> Vec<StockLine> {
        self.items
            .iter()
            .map(|item| StockLine::new(item, self.claims_on(&item.id).to_vec()))
            .collect()
    }

    pub fn claims_on(&self, item_id: &str) -> &[Claim] {
        self.claims.get(item_id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn name_of(&self, member_id: &str) -> String {
        self.names
            .get(member_id)
            .cloned()
            .unwrap_or_else(|| SOMEONE.to_string())
    }

    pub fn saved_for(&self, item: &Item) -> Vec<SavedFor> {
        self.claims_on(&item.id)
            .iter()
            .map(|claim| self.saved_for_claim(claim, &item.unit))
            .collect()
    }

    pub fn saved_for_claim(&self, claim: &Claim, unit: &str) -> SavedFor {
        let (reservation_id, meal_plan_id) = match &claim.source {
            ClaimSource::Reservation { reservation_id } => (Some(reservation_id.clone()), None),
            ClaimSource::MealPlan { plan_id } => (None, Some(plan_id.clone())),
        };
        SavedFor {
            by: self.name_of(&claim.member_id),
            by_member_id: claim.member_id.clone(),
            purpose: claim.purpose.clone(),
            day: claim.day,
            amount: claim.quantity.map(|quantity| describe(quantity, unit)),
            reservation_id,
            meal_plan_id,
        }
    }
}

impl Household {
    pub async fn held_stock(&self) -> HouseholdResult<HeldStock> {
        let items = self.every_item().await?;
        let plans = self.every_meal_plan().await?;
        let today = self.clock.now().date();
        let claims = claims_by_item(active_claims(&items, &plans, today));
        let names = self
            .members()
            .await?
            .into_iter()
            .map(|member| (member.id, member.name))
            .collect();
        Ok(HeldStock {
            items,
            claims,
            names,
        })
    }
}
