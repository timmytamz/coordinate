use chrono::NaiveDate;

use super::claims::has_lapsed;
use super::holding::HeldStock;
use super::model::Reservation;
use super::requests::SavingDraft;
use super::views::{SavingOutcome, SavingView};
use crate::household::Household;
use crate::inventory::model::Item;
use crate::meal_plans::amounts::{describe, required_amount};
use crate::meal_plans::coverage::{Cover, Need, cover};
use crate::meal_plans::names::is_same_food;
use crate::members::model::Actor;
use crate::members::service::required_text;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

struct Taken {
    item_id: String,
    quantity: f64,
    short_by: Option<f64>,
}

fn taken_from(found: Cover, name: &str, held: &HeldStock) -> HouseholdResult<Taken> {
    match found {
        Cover::AtHome {
            item_id,
            taken: Some(quantity),
        } => Ok(Taken {
            item_id,
            quantity,
            short_by: None,
        }),
        Cover::PartlyAtHome {
            item_id,
            taken,
            short_by,
        } => Ok(Taken {
            item_id,
            quantity: taken,
            short_by: Some(short_by),
        }),
        Cover::AmountUnclear { item_id } => Err(not_in_its_unit(name, &item_id, held)),
        Cover::AtHome { taken: None, .. } | Cover::Missing { .. } => Err(already_saved(name, held)),
    }
}

fn how_much_to_save(name: &str, held: &HeldStock) -> HouseholdError {
    let free: Vec<String> = held
        .lines()
        .iter()
        .filter(|line| is_same_food(&line.name, name) && line.free() > 0.0)
        .map(|line| describe(line.free(), &line.unit))
        .collect();
    if free.is_empty() {
        return already_saved(name, held);
    }
    HouseholdError::Invalid(format!(
        "Say how much {} to save: {} is free.",
        name.trim(),
        free.join(" and ")
    ))
}

fn not_in_its_unit(name: &str, item_id: &str, held: &HeldStock) -> HouseholdError {
    let unit = held
        .items
        .iter()
        .find(|item| item.id == item_id)
        .map(|item| item.unit.trim())
        .unwrap_or_default();
    HouseholdError::Invalid(match unit {
        "" => format!("Say how many {} to save, as a number.", name.trim()),
        unit => format!(
            "Say how much {} to save in {unit}, the way it's counted here.",
            name.trim()
        ),
    })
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
        let Some(quantity) = draft.quantity else {
            return Err(how_much_to_save(&draft.name, &held));
        };
        let need = Need {
            name: draft.name.clone(),
            quantity: Some(required_amount(quantity)?),
            unit: draft.unit.clone(),
        };
        let taken = taken_from(cover(&need, &mut held.lines()), &draft.name, &held)?;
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
        amount: describe(reservation.quantity, &item.unit),
        is_lapsed: has_lapsed(&reservation.needed_by, today),
    }
}
