use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reservation {
    pub id: String,
    pub member_id: String,
    pub purpose: String,
    pub quantity: Option<f64>,
    pub needed_by: Option<NaiveDate>,
    pub reserved_at: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClaimSource {
    Reservation { reservation_id: String },
    MealPlan { plan_id: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Claim {
    pub item_id: String,
    pub member_id: String,
    pub purpose: String,
    pub day: Option<NaiveDate>,
    pub quantity: Option<f64>,
    pub source: ClaimSource,
}

impl Claim {
    pub fn is_unknown_amount_held_by_a_person(&self) -> bool {
        self.quantity.is_none() && matches!(self.source, ClaimSource::Reservation { .. })
    }
}
