use super::amounts::{checked_amount, describe};
use super::coverage::{Cover, Need, StockLine, cover};
use super::money::checked_price;
use super::names::is_same_food;
use super::requests::NeedDraft;
use super::stock::stock_lines;
use super::views::{CheckedNeed, HomeCheck, MissingAdded};
use crate::household::Household;
use crate::inventory::model::Item;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdResult, invalid};
use crate::shopping::model::{ShoppingDetails, ShoppingDraft, ShoppingEntry, ShoppingSection};

struct Checked {
    report: CheckedNeed,
    short_by: Option<Option<f64>>,
}

fn checked_need(
    need: &NeedDraft,
    stock: &mut [StockLine],
    items: &[Item],
    list: &[ShoppingEntry],
) -> Checked {
    let wanted = Need {
        name: need.name.clone(),
        quantity: need.quantity,
        unit: need.unit.clone(),
    };
    let found = cover(&wanted, stock);
    let item_id = match &found {
        Cover::AtHome { item_id, .. }
        | Cover::PartlyAtHome { item_id, .. }
        | Cover::AmountUnclear { item_id } => Some(item_id.clone()),
        Cover::Missing { .. } => None,
    };
    let item = item_id.and_then(|id| items.iter().find(|item| item.id == id));
    let (status, short_by) = match found {
        Cover::AtHome { .. } => (HomeCheck::AtHome, None),
        Cover::AmountUnclear { .. } => (HomeCheck::AmountUnclear, None),
        Cover::PartlyAtHome { short_by, .. } => (HomeCheck::SomeAtHome, Some(Some(short_by))),
        Cover::Missing { short_by } => (HomeCheck::Missing, Some(short_by)),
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
            on_shopping_list: list
                .iter()
                .any(|entry| is_same_food(&entry.name, &need.name)),
        },
        short_by,
    }
}

impl Household {
    async fn check_each(&self, needs: &[NeedDraft]) -> HouseholdResult<Vec<Checked>> {
        if needs.is_empty() {
            return invalid("Say what you need");
        }
        for need in needs {
            checked_price(need.estimated_cost)?;
            checked_amount(need.quantity)?;
        }
        let items = self.every_item().await?;
        let list = self.shopping_list().await?;
        let mut stock = stock_lines(&items, &self.every_meal_plan().await?);
        Ok(needs
            .iter()
            .map(|need| checked_need(need, &mut stock, &items, &list))
            .collect())
    }

    pub async fn check_what_we_have(
        &self,
        needs: &[NeedDraft],
    ) -> HouseholdResult<Vec<CheckedNeed>> {
        Ok(self
            .check_each(needs)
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
        for (need, checked) in needs.iter().zip(self.check_each(needs).await?) {
            match (checked.report.status, checked.short_by) {
                (HomeCheck::AtHome, _) => outcome.already_at_home.push(checked.report),
                (HomeCheck::AmountUnclear, _) => outcome.check_amount.push(checked.report),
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
