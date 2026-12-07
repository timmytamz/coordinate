use chrono::NaiveDate;
use serde::Deserialize;

use super::model::Place;
use crate::meal_plans::amounts::amount_when_not_said;
use crate::platform::nullable::set_or_cleared;

#[derive(Debug, Clone, Deserialize)]
pub struct ItemDraft {
    pub name: String,
    pub place: Place,
    #[serde(default = "amount_when_not_said")]
    pub quantity: f64,
    #[serde(default)]
    pub unit: String,
    pub use_by: Option<NaiveDate>,
    pub low_at: Option<f64>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct AmountChange {
    pub change: f64,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct PlaceFilter {
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemChanges {
    pub name: Option<String>,
    pub place: Option<Place>,
    pub unit: Option<String>,
    #[serde(default, deserialize_with = "set_or_cleared")]
    pub use_by: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "set_or_cleared")]
    pub low_at: Option<Option<f64>>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PlaceChoice {
    pub place: Place,
}
