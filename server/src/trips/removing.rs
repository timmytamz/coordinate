use super::model::{Trip, TripEntry, TripList};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const REMOVALS_KEPT_FOR_UNDO: usize = 20;

fn taken_out<T: Clone>(entries: &mut Vec<T>, matches: impl Fn(&T) -> bool) -> Option<T> {
    let place = entries.iter().position(matches)?;
    Some(entries.remove(place))
}

fn take_out(trip: &mut Trip, list: TripList, entry_id: &str) -> Option<TripEntry> {
    match list {
        TripList::Plans => {
            taken_out(&mut trip.plans, |plan| plan.id == entry_id).map(TripEntry::Plans)
        }
        TripList::Costs => {
            taken_out(&mut trip.costs, |cost| cost.id == entry_id).map(TripEntry::Costs)
        }
        TripList::Payments => {
            taken_out(&mut trip.payments, |payment| payment.id == entry_id).map(TripEntry::Payments)
        }
        TripList::Packing => {
            taken_out(&mut trip.packing, |item| item.id == entry_id).map(TripEntry::Packing)
        }
        TripList::Ideas => {
            taken_out(&mut trip.ideas, |idea| idea.id == entry_id).map(TripEntry::Ideas)
        }
    }
}

pub fn remove(trip: &mut Trip, list: TripList, entry_id: &str) -> HouseholdResult<TripEntry> {
    let removed = take_out(trip, list, entry_id)
        .ok_or_else(|| HouseholdError::NotFound("That entry".into()))?;
    trip.recently_removed.push(removed.clone());
    let too_many = trip
        .recently_removed
        .len()
        .saturating_sub(REMOVALS_KEPT_FOR_UNDO);
    trip.recently_removed.drain(..too_many);
    Ok(removed)
}

fn add_back(trip: &mut Trip, entry: TripEntry) {
    match entry {
        TripEntry::Plans(plan) => trip.plans.push(plan),
        TripEntry::Costs(cost) => trip.costs.push(cost),
        TripEntry::Payments(payment) => trip.payments.push(payment),
        TripEntry::Packing(item) => trip.packing.push(item),
        TripEntry::Ideas(idea) => trip.ideas.push(idea),
    }
}

pub fn put_back(trip: &mut Trip, entry: &TripEntry) -> HouseholdResult<()> {
    let found = taken_out(&mut trip.recently_removed, |removed| removed == entry)
        .ok_or_else(|| HouseholdError::NotFound("That removed entry".into()))?;
    add_back(trip, found);
    Ok(())
}
