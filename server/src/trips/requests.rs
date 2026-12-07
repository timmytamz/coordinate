use crate::platform::nullable::set_or_cleared;
use chrono::NaiveDate;
use serde::Deserialize;

use super::model::{TripColour, TripEntry};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTrip {
    pub name: String,
    pub place: Option<String>,
    pub starts_on: NaiveDate,
    pub ends_on: Option<NaiveDate>,
    pub colour: Option<TripColour>,
    pub currency: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TripChanges {
    pub name: Option<String>,
    pub place: Option<String>,
    pub starts_on: Option<NaiveDate>,
    #[serde(default, deserialize_with = "set_or_cleared")]
    pub ends_on: Option<Option<NaiveDate>>,
    pub colour: Option<TripColour>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPlan {
    pub day: NaiveDate,
    pub time: Option<String>,
    pub title: String,
    pub detail: Option<String>,
    #[serde(default)]
    pub is_booked: bool,
    pub cost: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewCost {
    pub what: String,
    pub amount: f64,
    pub paid_by: Option<String>,
    pub shared_by: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPayment {
    pub from: String,
    pub to: String,
    pub amount: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPackingItem {
    pub name: String,
    pub bringer: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewIdea {
    pub title: String,
    pub detail: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdeaOnADay {
    pub day: NaiveDate,
    pub time: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packed {
    pub is_packed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vote {
    #[serde(default = "voting_by_default")]
    pub is_voting: bool,
}

fn voting_by_default() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Booked {
    pub is_booked: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutBack {
    pub entry: TripEntry,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuestName {
    pub name: String,
}
