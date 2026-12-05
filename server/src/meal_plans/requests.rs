use serde::Deserialize;

use super::model::Recipe;
use crate::inventory::model::Place;
use crate::shopping::model::ShoppingSection;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealPlanDraft {
    pub title: Option<String>,
    pub budget: Option<f64>,
    pub meals: Vec<MealDraft>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealDraft {
    pub day: String,
    pub dish: String,
    #[serde(default)]
    pub ingredients: Vec<NeedDraft>,
    pub recipe: Option<Recipe>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeedDraft {
    pub name: String,
    pub quantity: Option<f64>,
    #[serde(default)]
    pub unit: String,
    pub estimated_cost: Option<f64>,
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeedsList {
    pub needs: Vec<NeedDraft>,
    #[serde(default)]
    pub section: ShoppingSection,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealChoice {
    pub plan_id: String,
    pub meal_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanChoice {
    pub plan_id: String,
}
