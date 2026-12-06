use super::checks::{
    cents_from, clock_time, optional_detail, person_on_trip, room_for_one_more, short_text,
};
use super::model::{
    Author, PackingItem, Trip, TripCost, TripIdea, TripPayment, TripPerson, TripPlan,
};
use super::requests::{IdeaOnADay, NewCost, NewIdea, NewPackingItem, NewPayment, NewPlan};
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

pub struct Editor {
    pub author: Author,
    pub people: Vec<TripPerson>,
}

fn not_found(what: &str) -> HouseholdError {
    HouseholdError::NotFound(what.into())
}

impl Editor {
    fn everyone_still_here(&self) -> Vec<String> {
        self.people
            .iter()
            .filter(|person| !person.has_left)
            .map(|person| person.id.clone())
            .collect()
    }

    pub fn add_plan(&self, trip: &mut Trip, plan: NewPlan) -> HouseholdResult<()> {
        room_for_one_more(trip.plans.len())?;
        let title = short_text(&plan.title)?;
        if let Some(amount) = plan.cost {
            self.add_cost(
                trip,
                NewCost {
                    what: title.clone(),
                    amount,
                    paid_by: None,
                    shared_by: None,
                },
            )?;
        }
        trip.plans.push(TripPlan {
            id: new_id(),
            day: plan.day,
            time: clock_time(plan.time)?,
            title,
            detail: optional_detail(plan.detail)?,
            is_booked: plan.is_booked,
            added_by: self.author.clone(),
        });
        Ok(())
    }

    pub fn add_cost(&self, trip: &mut Trip, cost: NewCost) -> HouseholdResult<()> {
        room_for_one_more(trip.costs.len())?;
        let paid_by = match cost.paid_by {
            Some(named) => person_on_trip(&self.people, &named)?,
            None => self.author.person_id.clone(),
        };
        let shared_by = match cost.shared_by {
            Some(named) => named
                .iter()
                .map(|name| person_on_trip(&self.people, name))
                .collect::<HouseholdResult<Vec<String>>>()?,
            None => self.everyone_still_here(),
        };
        if shared_by.is_empty() {
            return invalid("Pick at least one person to share it.");
        }
        trip.costs.push(TripCost {
            id: new_id(),
            what: short_text(&cost.what)?,
            cents: cents_from(cost.amount)?,
            paid_by,
            shared_by,
            added_by: self.author.clone(),
        });
        Ok(())
    }

    pub fn add_payment(&self, trip: &mut Trip, payment: NewPayment) -> HouseholdResult<()> {
        room_for_one_more(trip.payments.len())?;
        let from = person_on_trip(&self.people, &payment.from)?;
        let to = person_on_trip(&self.people, &payment.to)?;
        if from == to {
            return invalid("Someone can't pay themselves back.");
        }
        trip.payments.push(TripPayment {
            id: new_id(),
            from,
            to,
            cents: cents_from(payment.amount)?,
            added_by: self.author.clone(),
        });
        Ok(())
    }

    pub fn add_packing(&self, trip: &mut Trip, item: NewPackingItem) -> HouseholdResult<()> {
        room_for_one_more(trip.packing.len())?;
        let bringer = item
            .bringer
            .map(|named| person_on_trip(&self.people, &named))
            .transpose()?;
        trip.packing.push(PackingItem {
            id: new_id(),
            name: short_text(&item.name)?,
            bringer,
            is_packed: false,
            added_by: self.author.clone(),
        });
        Ok(())
    }

    pub fn add_idea(&self, trip: &mut Trip, idea: NewIdea) -> HouseholdResult<()> {
        room_for_one_more(trip.ideas.len())?;
        trip.ideas.push(TripIdea {
            id: new_id(),
            title: short_text(&idea.title)?,
            detail: optional_detail(idea.detail)?,
            votes: Vec::new(),
            added_by: self.author.clone(),
        });
        Ok(())
    }

    pub fn vote(&self, trip: &mut Trip, idea_id: &str, is_voting: bool) -> HouseholdResult<()> {
        let idea = trip
            .ideas
            .iter_mut()
            .find(|idea| idea.id == idea_id)
            .ok_or_else(|| not_found("That idea"))?;
        idea.votes.retain(|voter| *voter != self.author.person_id);
        if is_voting {
            idea.votes.push(self.author.person_id.clone());
        }
        Ok(())
    }

    pub fn idea_onto_day(
        &self,
        trip: &mut Trip,
        idea_id: &str,
        when: IdeaOnADay,
    ) -> HouseholdResult<()> {
        let place = trip
            .ideas
            .iter()
            .position(|idea| idea.id == idea_id)
            .ok_or_else(|| not_found("That idea"))?;
        let idea = trip.ideas[place].clone();
        self.add_plan(
            trip,
            NewPlan {
                day: when.day,
                time: when.time,
                title: idea.title,
                detail: idea.detail,
                is_booked: false,
                cost: None,
            },
        )?;
        trip.ideas.remove(place);
        Ok(())
    }

    pub fn pack(&self, trip: &mut Trip, item_id: &str, is_packed: bool) -> HouseholdResult<()> {
        let item = trip
            .packing
            .iter_mut()
            .find(|item| item.id == item_id)
            .ok_or_else(|| not_found("That packing item"))?;
        item.is_packed = is_packed;
        Ok(())
    }

    pub fn book(&self, trip: &mut Trip, plan_id: &str, is_booked: bool) -> HouseholdResult<()> {
        let plan = trip
            .plans
            .iter_mut()
            .find(|plan| plan.id == plan_id)
            .ok_or_else(|| not_found("That plan"))?;
        plan.is_booked = is_booked;
        Ok(())
    }
}
