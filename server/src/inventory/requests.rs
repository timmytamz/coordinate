use chrono::NaiveDate;
use serde::Deserialize;

use super::model::Place;
use crate::meal_plans::amounts::amount_when_not_said;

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
