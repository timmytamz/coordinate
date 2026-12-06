use chrono::NaiveDate;
use serde::Serialize;

use super::model::{Author, PackingItem, TripColour, TripPayment, TripPerson, TripPlan};
use super::money_model::Transfer;

#[derive(Debug, Clone, Serialize)]
pub struct TripSummary {
    pub id: String,
    pub name: String,
    pub place: Option<String>,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub colour: TripColour,
    pub days_to_go: i64,
    pub is_over: bool,
    pub people_count: usize,
    pub plan_count: usize,
    pub idea_count: usize,
    pub spent_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Viewer {
    pub person_id: String,
    pub is_guest: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DayView {
    pub day: NaiveDate,
    pub plans: Vec<TripPlan>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Share {
    pub person_id: String,
    pub cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CostView {
    pub id: String,
    pub what: String,
    pub cents: i64,
    pub paid_by: String,
    pub shares: Vec<Share>,
    pub added_by: Author,
}

#[derive(Debug, Clone, Serialize)]
pub struct IdeaView {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    pub votes: usize,
    pub has_my_vote: bool,
    pub added_by: Author,
}

#[derive(Debug, Clone, Serialize)]
pub struct InviteView {
    pub is_on: bool,
    pub link_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TripView {
    #[serde(flatten)]
    pub summary: TripSummary,
    pub currency: String,
    pub you: Viewer,
    pub people: Vec<TripPerson>,
    pub days: Vec<DayView>,
    pub costs: Vec<CostView>,
    pub payments: Vec<TripPayment>,
    pub balances: Vec<Share>,
    pub settle_up: Vec<Transfer>,
    pub packing: Vec<PackingItem>,
    pub packed_count: usize,
    pub ideas: Vec<IdeaView>,
    pub invite: Option<InviteView>,
    pub agent_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InvitePreview {
    pub trip_name: String,
    pub place: Option<String>,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub colour: TripColour,
    pub invited_by: String,
    pub first_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JoinedTrip {
    pub trip_id: String,
    pub guest_id: String,
    pub agent_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemovedEntry {
    pub removed: super::model::TripEntry,
}
