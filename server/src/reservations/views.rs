use chrono::NaiveDate;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SavedFor {
    pub by: String,
    pub by_member_id: String,
    pub purpose: String,
    pub day: Option<NaiveDate>,
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reservation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meal_plan_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedForCheck {
    #[serde(flatten)]
    pub saved: SavedFor,
    pub is_yours: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavingView {
    pub id: String,
    pub item_id: String,
    pub name: String,
    pub by: String,
    pub by_member_id: String,
    pub purpose: String,
    pub needed_by: Option<NaiveDate>,
    pub amount: Option<String>,
    pub is_lapsed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavingOutcome {
    pub saving: SavingView,
    pub short_by: Option<String>,
    pub is_amount_unclear: bool,
}
