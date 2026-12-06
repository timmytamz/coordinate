use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trip {
    pub id: String,
    pub name: String,
    pub place: Option<String>,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub colour: TripColour,
    pub currency: String,
    pub invite_nonce: Option<String>,
    #[serde(default)]
    pub plans: Vec<TripPlan>,
    #[serde(default)]
    pub costs: Vec<TripCost>,
    #[serde(default)]
    pub payments: Vec<TripPayment>,
    #[serde(default)]
    pub packing: Vec<PackingItem>,
    #[serde(default)]
    pub ideas: Vec<TripIdea>,
    #[serde(default)]
    pub recently_removed: Vec<TripEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TripColour {
    Salmon,
    Butter,
    Pink,
    #[default]
    Sky,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    pub person_id: String,
    pub name: String,
    pub agent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TripPlan {
    pub id: String,
    pub day: NaiveDate,
    pub time: Option<String>,
    pub title: String,
    pub detail: Option<String>,
    pub is_booked: bool,
    pub added_by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TripCost {
    pub id: String,
    pub what: String,
    pub cents: i64,
    pub paid_by: String,
    pub shared_by: Vec<String>,
    pub added_by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TripPayment {
    pub id: String,
    pub from: String,
    pub to: String,
    pub cents: i64,
    pub added_by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackingItem {
    pub id: String,
    pub name: String,
    pub bringer: Option<String>,
    pub is_packed: bool,
    pub added_by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TripIdea {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    pub votes: Vec<String>,
    pub added_by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "list", rename_all = "snake_case")]
pub enum TripEntry {
    Plans(TripPlan),
    Costs(TripCost),
    Payments(TripPayment),
    Packing(PackingItem),
    Ideas(TripIdea),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TripList {
    Plans,
    Costs,
    Payments,
    Packing,
    Ideas,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TripPerson {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub is_guest: bool,
    pub has_left: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub id: String,
    pub trip_id: String,
    pub name: String,
    pub colour: String,
    pub has_left: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoredTrip {
    pub household_id: String,
    pub trip: Trip,
}
