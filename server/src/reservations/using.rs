use super::model::Reservation;
use super::requests::SavingUse;
use super::saving::saving_view;
use super::views::SavingView;
use crate::household::Household;
use crate::inventory::model::Item;
use crate::meal_plans::amounts::{checked_amount, rounded};
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};

fn position_in(item: &Item, reservation_id: &str) -> Option<usize> {
    item.reservations
        .iter()
        .position(|reservation| reservation.id == reservation_id)
}

impl Household {
    pub async fn list_reservations(&self) -> HouseholdResult<Vec<SavingView>> {
        let held = self.held_stock().await?;
        let today = self.clock.now().date();
        Ok(held
            .items
            .iter()
            .flat_map(|item| {
                item.reservations.iter().map(|reservation| {
                    saving_view(
                        item,
                        reservation,
                        held.name_of(&reservation.member_id),
                        today,
                    )
                })
            })
            .collect())
    }

    pub async fn release_reservation(
        &self,
        actor: &Actor,
        reservation_id: &str,
    ) -> HouseholdResult<()> {
        let (mut item, index) = self.item_holding(reservation_id).await?;
        let released = item.reservations.remove(index);
        let summary = format!("Freed {} (was for {})", item.name, released.purpose);
        self.store_item(actor, &item, summary).await
    }

    pub async fn use_reservation(&self, actor: &Actor, used: SavingUse) -> HouseholdResult<()> {
        checked_amount(used.quantity)?;
        let (mut item, index) = self.item_holding(&used.reservation_id).await?;
        let reservation = &mut item.reservations[index];
        let summary = format!("Used {} for {}", item.name, reservation.purpose);
        let Some(amount_used) = used.quantity.or(reservation.quantity) else {
            item.reservations.remove(index);
            return self.store_item(actor, &item, summary).await;
        };
        if amount_used <= 0.0 {
            return invalid("Say how much was used");
        }
        if !keeps_the_rest(reservation, amount_used) {
            item.reservations.remove(index);
        }
        item.quantity = rounded(item.quantity - amount_used).max(0.0);
        self.store_item(actor, &item, summary).await
    }

    async fn item_holding(&self, reservation_id: &str) -> HouseholdResult<(Item, usize)> {
        self.every_item()
            .await?
            .into_iter()
            .find_map(|item| position_in(&item, reservation_id).map(|index| (item, index)))
            .ok_or_else(|| HouseholdError::NotFound("That saving".into()))
    }
}

fn keeps_the_rest(reservation: &mut Reservation, amount_used: f64) -> bool {
    let Some(saved) = reservation.quantity else {
        return false;
    };
    let left = rounded(saved - amount_used);
    reservation.quantity = Some(left);
    left > 0.0
}
