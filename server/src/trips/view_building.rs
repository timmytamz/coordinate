use chrono::NaiveDate;

use super::model::{Trip, TripCost, TripPerson, TripPlan};
use super::money::{balances, settle_up, split_evenly};
use super::views::{CostView, DayView, IdeaView, InviteView, Share, TripSummary, TripView, Viewer};

pub struct ViewContext {
    pub people: Vec<TripPerson>,
    pub viewer: Viewer,
    pub today: NaiveDate,
    pub invite: Option<InviteView>,
    pub agent_path: Option<String>,
}

pub fn summarise(trip: &Trip, people_count: usize, today: NaiveDate) -> TripSummary {
    let last_day = trip.ends_on.unwrap_or(trip.starts_on);
    TripSummary {
        id: trip.id.clone(),
        name: trip.name.clone(),
        place: trip.place.clone(),
        starts_on: trip.starts_on,
        ends_on: trip.ends_on,
        colour: trip.colour,
        days_to_go: (trip.starts_on - today).num_days(),
        is_over: last_day < today,
        people_count,
        plan_count: trip.plans.len(),
        idea_count: trip.ideas.len(),
        spent_cents: spent(trip),
    }
}

fn spent(trip: &Trip) -> i64 {
    trip.costs.iter().map(|cost| cost.cents).sum()
}

fn days(trip: &Trip) -> Vec<DayView> {
    let last_day = trip.ends_on.unwrap_or(trip.starts_on);
    let mut every_day: Vec<NaiveDate> = trip
        .starts_on
        .iter_days()
        .take_while(|day| *day <= last_day)
        .chain(trip.plans.iter().map(|plan| plan.day))
        .collect();
    every_day.sort();
    every_day.dedup();
    every_day
        .into_iter()
        .map(|day| DayView {
            day,
            plans: plans_on(trip, day),
        })
        .collect()
}

fn plans_on(trip: &Trip, day: NaiveDate) -> Vec<TripPlan> {
    let mut plans: Vec<TripPlan> = trip
        .plans
        .iter()
        .filter(|plan| plan.day == day)
        .cloned()
        .collect();
    plans.sort_by(|first, second| {
        first
            .time
            .is_none()
            .cmp(&second.time.is_none())
            .then(first.time.cmp(&second.time))
    });
    plans
}

fn shares_of(cost: &TripCost) -> Vec<Share> {
    split_evenly(cost.cents, &cost.shared_by)
        .into_iter()
        .map(|(person_id, cents)| Share { person_id, cents })
        .collect()
}

fn cost_view(cost: &TripCost) -> CostView {
    CostView {
        id: cost.id.clone(),
        what: cost.what.clone(),
        cents: cost.cents,
        paid_by: cost.paid_by.clone(),
        shares: shares_of(cost),
        added_by: cost.added_by.clone(),
    }
}

type PersonAmounts = Vec<(String, i64)>;

fn money_moved(trip: &Trip) -> (PersonAmounts, PersonAmounts) {
    let mut paid: PersonAmounts = trip
        .costs
        .iter()
        .map(|cost| (cost.paid_by.clone(), cost.cents))
        .collect();
    let mut owed: PersonAmounts = trip
        .costs
        .iter()
        .flat_map(shares_of)
        .map(|share| (share.person_id, share.cents))
        .collect();
    for payment in &trip.payments {
        paid.push((payment.from.clone(), payment.cents));
        owed.push((payment.to.clone(), payment.cents));
    }
    (paid, owed)
}

fn ideas(trip: &Trip, viewer: &Viewer) -> Vec<IdeaView> {
    let mut ideas: Vec<IdeaView> = trip
        .ideas
        .iter()
        .map(|idea| IdeaView {
            id: idea.id.clone(),
            title: idea.title.clone(),
            detail: idea.detail.clone(),
            votes: idea.votes.len(),
            has_my_vote: idea.votes.contains(&viewer.person_id),
            added_by: idea.added_by.clone(),
        })
        .collect();
    ideas.sort_by_key(|idea| std::cmp::Reverse(idea.votes));
    ideas
}

pub fn build_view(trip: &Trip, context: ViewContext) -> TripView {
    let (paid, owed) = money_moved(trip);
    let balances = balances(&paid, &owed);
    TripView {
        summary: summarise(trip, context.people.len(), context.today),
        currency: trip.currency.clone(),
        days: days(trip),
        costs: trip.costs.iter().map(cost_view).collect(),
        payments: trip.payments.clone(),
        settle_up: settle_up(&balances),
        balances: balances
            .into_iter()
            .map(|(person_id, cents)| Share { person_id, cents })
            .collect(),
        packed_count: trip.packing.iter().filter(|item| item.is_packed).count(),
        packing: trip.packing.clone(),
        ideas: ideas(trip, &context.viewer),
        you: context.viewer,
        people: context.people,
        invite: context.invite,
        agent_path: context.agent_path,
    }
}
