use chrono::NaiveDate;
use serde::Serialize;

use super::model::RecipeStep;
use crate::inventory::model::Place;
use crate::reservations::views::SavedForCheck;

#[derive(Debug, Clone, Serialize)]
pub struct MealPlanView {
    pub id: String,
    pub title: String,
    pub starts_on: Option<NaiveDate>,
    pub ends_on: Option<NaiveDate>,
    pub budget: Option<f64>,
    pub estimated_spend: f64,
    pub budget_left: Option<f64>,
    pub unpriced_count: usize,
    pub from_home_count: usize,
    pub to_buy_count: usize,
    pub meals: Vec<MealView>,
    pub to_buy: Vec<ToBuyView>,
    pub from_home: Vec<FromHomeView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MealView {
    pub id: String,
    pub day: NaiveDate,
    pub weekday: String,
    pub dish: String,
    pub cooked: bool,
    pub ingredients: Vec<IngredientView>,
    pub recipe: Option<RecipeView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IngredientStatus {
    FromHome,
    ToBuy,
    MissingNow,
    AmountUnclear,
}

#[derive(Debug, Clone, Serialize)]
pub struct IngredientView {
    pub name: String,
    pub amount: Option<String>,
    pub status: IngredientStatus,
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecipeView {
    pub serves: Option<u32>,
    pub steps: Vec<RecipeStep>,
    pub total_minutes: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToBuyView {
    pub id: String,
    pub name: String,
    pub amount: Option<String>,
    pub estimated_cost: Option<f64>,
    pub bought: bool,
    pub sent_to: Option<String>,
    pub for_days: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FromHomeView {
    pub item_id: String,
    pub name: String,
    pub amount: Option<String>,
    pub place: Place,
    pub for_days: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeCheck {
    AtHome,
    SomeAtHome,
    AmountUnclear,
    AskFirst,
    SavedByYou,
    Missing,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckedNeed {
    pub name: String,
    pub status: HomeCheck,
    pub have: Option<String>,
    pub place: Option<Place>,
    pub to_buy: Option<String>,
    pub on_shopping_list: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub saved_for: Vec<SavedForCheck>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MissingAdded {
    pub added: Vec<crate::shopping::model::ShoppingEntry>,
    pub already_at_home: Vec<CheckedNeed>,
    pub already_on_list: Vec<String>,
    pub check_amount: Vec<CheckedNeed>,
}
