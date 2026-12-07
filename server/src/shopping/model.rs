use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use super::aisles::Aisle;
use crate::inventory::model::Place;
use crate::meal_plans::amounts::amount_when_not_said;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShoppingSection {
    #[default]
    Everyday,
    MealPrep,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingEntry {
    pub id: String,
    pub name: String,
    pub added_by: String,
    pub bought_at: Option<NaiveDateTime>,
    #[serde(default)]
    pub section: ShoppingSection,
    #[serde(default = "amount_when_not_said")]
    pub quantity: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meal_plan_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_when_bought: Option<Place>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<NaiveDateTime>,
    #[serde(default)]
    pub aisle: Option<Aisle>,
    #[serde(default)]
    pub aisle_chosen: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShoppingDraft {
    pub name: String,
    #[serde(default = "amount_when_not_said")]
    pub quantity: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub section: ShoppingSection,
    #[serde(default)]
    pub aisle: Option<Aisle>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AisleChange {
    pub aisle: Aisle,
}

#[derive(Debug, Clone, Serialize)]
pub struct AisleGroup {
    pub aisle: Aisle,
    pub name: &'static str,
    pub entries: Vec<ShoppingEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShoppingByAisle {
    pub aisles: Vec<AisleGroup>,
}

#[derive(Debug, Clone, Default)]
pub struct ShoppingDetails {
    pub estimated_cost: Option<f64>,
    pub meal_plan_id: Option<String>,
    pub place_when_bought: Option<Place>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceChange {
    pub estimated_cost: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendingChoice {
    pub meal_plan_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentRecord {
    pub to: String,
    pub meal_plan_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ListToSend {
    pub lines: Vec<String>,
    pub text: String,
    pub items: Vec<LineToSend>,
    pub estimated_total: f64,
    pub unpriced_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct LineToSend {
    pub entry_id: String,
    pub name: String,
    pub amount: String,
    pub estimated_cost: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct SectionChoice {
    pub section: Option<ShoppingSection>,
}
