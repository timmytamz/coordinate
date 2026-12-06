use super::amounts::{checked_amount, describe};
use super::coverage::{Cover, Need, StockLine, cover};
use super::merging::merged_needs;
use super::money::checked_price;
use super::names::is_same_food;
use super::requests::NeedDraft;
use super::views::{CheckedNeed, HomeCheck, MissingAdded};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::reservations::holding::HeldStock;
use crate::reservations::views::SavedForCheck;
use crate::shopping::model::{ShoppingDetails, ShoppingDraft, ShoppingEntry, ShoppingSection};

struct Checked {
    report: CheckedNeed,
    short_by: Option<Option<f64>>,
}

struct Asking<'held> {
    held: &'held HeldStock,
    list: &'held [ShoppingEntry],
    viewer_id: &'held str,
}

fn saved_for_same_food(need: &NeedDraft, asking: &Asking) -> Vec<SavedForCheck> {
    asking
        .held
        .items
        .iter()
        .filter(|item| is_same_food(&item.name, &need.name))
        .flat_map(|item| asking.held.saved_for(item))
        .map(|saved| SavedForCheck {
            is_yours: saved.by_member_id == asking.viewer_id,
            saved,
        })
        .collect()
}

fn checked_need(need: &NeedDraft, stock: &mut [StockLine], asking: &Asking) -> Checked {
    let wanted = Need {
        name: need.name.clone(),
        quantity: need.quantity,
        unit: need.unit.clone(),
    };
    let found = cover(&wanted, stock);
    let item_id = match &found {
        Cover::AtHome { item_id, .. }
        | Cover::PartlyAtHome { item_id, .. }
        | Cover::AmountUnclear { item_id }
        | Cover::AskFirst { item_id } => Some(item_id.clone()),
        Cover::Missing { .. } => None,
    };
    let item = item_id.and_then(|id| asking.held.items.iter().find(|item| item.id == id));
    let (status, short_by) = match found {
        Cover::AtHome { .. } => (HomeCheck::AtHome, None),
        Cover::AmountUnclear { .. } => (HomeCheck::AmountUnclear, None),
        Cover::AskFirst { .. } => (HomeCheck::AskFirst, None),
        Cover::PartlyAtHome { short_by, .. } => (HomeCheck::SomeAtHome, Some(Some(short_by))),
        Cover::Missing { short_by } => (HomeCheck::Missing, Some(short_by)),
    };
    let saved_for = saved_for_same_food(need, asking);
    let (status, short_by) = match status {
        HomeCheck::AtHome | HomeCheck::AmountUnclear => (status, short_by),
        _ if saved_for
            .iter()
            .any(|saved| saved.is_yours && saved.saved.reservation_id.is_some()) =>
        {
            (HomeCheck::SavedByYou, None)
        }
        _ => (status, short_by),
    };
    Checked {
        report: CheckedNeed {
            name: need.name.trim().to_string(),
            status,
            have: item.map(|item| describe(item.quantity, &item.unit)),
            place: item.map(|item| item.place),
            to_buy: short_by
                .flatten()
                .map(|quantity| describe(quantity, &need.unit)),
            on_shopping_list: asking
                .list
                .iter()
                .any(|entry| is_same_food(&entry.name, &need.name)),
            saved_for,
        },
        short_by,
    }
}

impl Household {
    async fn check_each(
        &self,
        viewer_id: &str,
        needs: &[NeedDraft],
    ) -> HouseholdResult<Vec<Checked>> {
        if needs.is_empty() {
            return invalid("Say what you need");
        }
        for need in needs {
            checked_price(need.estimated_cost)?;
            checked_amount(need.quantity)?;
        }
        let held = self.held_stock().await?;
        let list = self.shopping_list().await?;
        let asking = Asking {
            held: &held,
            list: &list,
            viewer_id,
        };
        let mut stock = held.lines();
        Ok(needs
            .iter()
            .map(|need| checked_need(need, &mut stock, &asking))
            .collect())
    }

    pub async fn check_what_we_have(
        &self,
        actor: &Actor,
        needs: &[NeedDraft],
    ) -> HouseholdResult<Vec<CheckedNeed>> {
        Ok(self
            .check_each(&actor.member.id, needs)
            .await?
            .into_iter()
            .map(|checked| checked.report)
            .collect())
    }

    pub async fn add_missing_to_shopping(
        &self,
        actor: &Actor,
        needs: &[NeedDraft],
        section: ShoppingSection,
    ) -> HouseholdResult<MissingAdded> {
        let mut outcome = MissingAdded {
            added: Vec::new(),
            already_at_home: Vec::new(),
            already_on_list: Vec::new(),
            check_amount: Vec::new(),
        };
        let needs = merged_needs(needs);
        for (need, checked) in needs
            .iter()
            .zip(self.check_each(&actor.member.id, &needs).await?)
        {
            match (checked.report.status, checked.short_by) {
                (HomeCheck::AtHome, _) => outcome.already_at_home.push(checked.report),
                (HomeCheck::AmountUnclear | HomeCheck::AskFirst | HomeCheck::SavedByYou, _) => {
                    outcome.check_amount.push(checked.report)
                }
                _ if checked.report.on_shopping_list => {
                    outcome.already_on_list.push(checked.report.name)
                }
                (_, short_by) => {
                    let details = ShoppingDetails {
                        quantity: short_by.flatten(),
                        unit: need.unit.clone(),
                        estimated_cost: checked_price(need.estimated_cost)?,
                        meal_plan_id: None,
                        place_when_bought: need.place,
                    };
                    let draft = ShoppingDraft {
                        name: need.name.clone(),
                        section,
                        aisle: None,
                    };
                    outcome
                        .added
                        .push(self.add_detailed_shopping(actor, draft, details).await?);
                }
            }
        }
        Ok(outcome)
    }
}
