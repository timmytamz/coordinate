use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::inventory::model::Place;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MealPlan {
    pub id: String,
    pub title: String,
    pub budget: Option<f64>,
    pub meals: Vec<Meal>,
    pub planned_by: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meal {
    pub id: String,
    pub day: NaiveDate,
    pub dish: String,
    pub ingredients: Vec<Ingredient>,
    pub recipe: Option<Recipe>,
    pub cooked_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ingredient {
    pub name: String,
    pub quantity: Option<f64>,
    pub unit: String,
    pub place: Place,
    pub saved: Vec<SavedFromHome>,
    pub to_buy: Option<BoughtFor>,
    pub is_amount_unclear: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedFromHome {
    pub item_id: String,
    pub quantity: Option<f64>,
    #[serde(default)]
    pub used_when_cooked: Option<f64>,
}

impl SavedFromHome {
    pub fn new(item_id: String, quantity: Option<f64>) -> SavedFromHome {
        SavedFromHome {
            item_id,
            quantity,
            used_when_cooked: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoughtFor {
    pub entry_id: String,
    pub quantity: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub serves: Option<u32>,
    pub steps: Vec<RecipeStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeStep {
    pub text: String,
    pub minutes: Option<u32>,
}

impl MealPlan {
    pub fn meal_mut(&mut self, meal_id: &str) -> Option<&mut Meal> {
        self.meals.iter_mut().find(|meal| meal.id == meal_id)
    }

    pub fn ingredients(&self) -> impl Iterator<Item = (&Meal, &Ingredient)> {
        self.meals.iter().flat_map(|meal| {
            meal.ingredients
                .iter()
                .map(move |ingredient| (meal, ingredient))
        })
    }
}
