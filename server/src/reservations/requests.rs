use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavingDraft {
    pub name: String,
    pub quantity: Option<f64>,
    #[serde(default)]
    pub unit: String,
    pub purpose: String,
    pub needed_by: Option<NaiveDate>,
    pub for_person: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavingChoice {
    pub reservation_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavingUse {
    pub reservation_id: String,
    pub quantity: Option<f64>,
}
