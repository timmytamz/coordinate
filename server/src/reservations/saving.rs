use chrono::NaiveDate;

use super::claims::has_lapsed;
use super::holding::HeldStock;
use super::model::Reservation;
use super::requests::SavingDraft;
use super::views::{SavingOutcome, SavingView};
use crate::household::Household;
use crate::inventory::model::Item;
use crate::meal_plans::amounts::{checked_amount, describe};
use crate::meal_plans::coverage::{Cover, Need, cover};
use crate::meal_plans::names::is_same_food;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

struct Taken {
    item_id: String,
    quantity: Option<f64>,
    short_by: Option<f64>,
    is_amount_unclear: bool,
}

fn taken_from(found: Cover) -> Option<Taken> {
    let taken = |item_id, quantity, short_by, is_amount_unclear| {
        Some(Taken {
            item_id,
            quantity,
            short_by,
            is_amount_unclear,
        })
    };
    match found {
        Cover::AtHome {
            item_id,
            taken: quantity,
        } => taken(item_id, quantity, None, false),
        Cover::PartlyAtHome {
            item_id,
            taken: quantity,
            short_by,
        } => taken(item_id, Some(quantity), Some(short_by), false),
        Cover::AmountUnclear { item_id } => taken(item_id, None, None, true),
        Cover::AskFirst { .. } | Cover::Missing { .. } => None,
    }
}

fn already_saved(name: &str, held: &HeldStock) -> HouseholdError {
    let holders: Vec<String> = held
        .items
        .iter()
        .filter(|item| is_same_food(&item.name, name))
        .flat_map(|item| held.saved_for(item))
        .map(|saved| format!("{} for {}", saved.by, saved.purpose))
        .collect();
    if holders.is_empty() {
        return HouseholdError::NotFound(format!("{} in the inventory", name.trim()));
    }
    HouseholdError::Conflict(format!(
        "No {} is free: it's saved by {}. Ask them first, or add it to the shopping list.",
        name.trim(),
        holders.join(", ")
    ))
}

impl Household {
    pub async fn reserve_item(
        &self,
        actor: &Actor,
        draft: SavingDraft,
    ) -> HouseholdResult<SavingOutcome> {
        let purpose = required_text(&draft.purpose, "Say what it's saved for")?;
        checked_amount(draft.quantity)?;
        if draft.quantity == Some(0.0) {
            return invalid("Save more than zero, or leave the amount out");
        }
        if draft
            .needed_by
            .is_some_and(|day| day < self.clock.now().date())
        {
            return invalid("That day has passed");
        }
        let member = match draft.for_person.as_deref() {
            Some(name) => self.member_named(name).await?,
            None => actor.member.clone(),
        };
        let held = self.held_stock().await?;
        let need = Need {
            name: draft.name.clone(),
            quantity: draft.quantity,
            unit: draft.unit.clone(),
        };
        let taken = taken_from(cover(&need, &mut held.lines()))
            .ok_or_else(|| already_saved(&draft.name, &held))?;
        let mut item = self.item(&taken.item_id).await?;
        let reservation = Reservation {
            id: new_id(),
            member_id: member.id.clone(),
            purpose,
            quantity: taken.quantity,
            needed_by: draft.needed_by,
            reserved_at: self.clock.now(),
        };
        let saving = saving_view(&item, &reservation, member.name, self.clock.now().date());
        item.reservations.push(reservation);
        let summary = format!("Saved {} for {}", item.name, saving.purpose);
        self.store_item(actor, &item, summary).await?;
        Ok(SavingOutcome {
            saving,
            short_by: taken
                .short_by
                .map(|quantity| describe(quantity, &draft.unit)),
            is_amount_unclear: taken.is_amount_unclear,
        })
    }
}

pub fn saving_view(
    item: &Item,
    reservation: &Reservation,
    by: String,
    today: NaiveDate,
) -> SavingView {
    SavingView {
        id: reservation.id.clone(),
        item_id: item.id.clone(),
        name: item.name.clone(),
        by,
        by_member_id: reservation.member_id.clone(),
        purpose: reservation.purpose.clone(),
        needed_by: reservation.needed_by,
        amount: reservation
            .quantity
            .map(|quantity| describe(quantity, &item.unit)),
        is_lapsed: has_lapsed(&reservation.needed_by, today),
    }
}
