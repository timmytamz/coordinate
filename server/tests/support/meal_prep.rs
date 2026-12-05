use serde_json::{Value, json};

use super::TestHome;

pub const MONDAY: &str = "2026-12-07";
pub const TUESDAY: &str = "2026-12-08";
pub const THURSDAY: &str = "2026-12-10";

pub fn needed(name: &str, quantity: f64, unit: &str) -> Value {
    json!({"name": name, "quantity": quantity, "unit": unit})
}

pub fn needed_at_price(name: &str, quantity: f64, unit: &str, price: f64) -> Value {
    json!({"name": name, "quantity": quantity, "unit": unit, "estimated_cost": price})
}

pub fn dinner(day: &str, dish: &str, ingredients: Vec<Value>) -> Value {
    json!({"day": day, "dish": dish, "ingredients": ingredients})
}

pub fn week_of(budget: f64, meals: Vec<Value>) -> Value {
    json!({"title": "Dinners for two", "budget": budget, "meals": meals})
}

pub fn chicken_stir_fry() -> Value {
    dinner(
        MONDAY,
        "Chicken & spinach stir-fry",
        vec![
            needed("Chicken thighs", 500.0, "g"),
            needed("Spinach", 1.0, "bag"),
            needed("Rice", 300.0, "g"),
            needed_at_price("Ginger", 1.0, "knob", 1.5),
        ],
    )
}

pub fn salmon_traybake() -> Value {
    dinner(
        TUESDAY,
        "Lemon salmon traybake",
        vec![
            needed_at_price("Salmon fillets", 2.0, "", 14.0),
            needed_at_price("Potatoes", 600.0, "g", 3.0),
        ],
    )
}

impl TestHome {
    pub async fn stocks_the_kitchen(&self) {
        let groceries = json!({"items": [
            {"name": "Chicken thighs", "place": "fridge", "quantity": 500, "unit": "g"},
            {"name": "Spinach", "place": "fridge", "quantity": 2, "unit": "bags"},
            {"name": "Rice", "place": "pantry", "quantity": 1, "unit": "kg"},
            {"name": "Eggs", "place": "fridge", "quantity": 6},
            {"name": "Milk", "place": "fridge", "quantity": 2, "unit": "L"}
        ]});
        self.alex_agent_uses("add_items", groceries).await;
    }

    pub async fn plans_the_week(&self, plan: Value) -> Value {
        let answer = self.alex_agent_uses("plan_meals", plan).await;
        assert!(!answer.is_error, "planning failed: {}", answer.text);
        answer.json()
    }

    pub async fn amount_in_inventory(&self, name: &str) -> Value {
        let items = self
            .alex_agent_uses("list_inventory", json!({}))
            .await
            .json();
        items
            .as_array()
            .into_iter()
            .flatten()
            .find(|item| item["name"] == json!(name))
            .map(|item| item["quantity"].clone())
            .unwrap_or(Value::Null)
    }

    pub async fn shopping_names(&self) -> Vec<String> {
        let entries = self
            .alex_agent_uses("list_shopping", json!({}))
            .await
            .json();
        entries
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| entry["name"].as_str().unwrap_or_default().to_string())
            .collect()
    }
}

pub fn ingredient_in<'plan>(plan: &'plan Value, dish: &str, name: &str) -> &'plan Value {
    plan["meals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|meal| meal["dish"] == json!(dish))
        .flat_map(|meal| meal["ingredients"].as_array().into_iter().flatten())
        .find(|ingredient| ingredient["name"] == json!(name))
        .unwrap_or_else(|| panic!("{name} is not in {dish}"))
}

pub fn meal_id(plan: &Value, dish: &str) -> String {
    plan["meals"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|meal| meal["dish"] == json!(dish))
        .and_then(|meal| meal["id"].as_str())
        .unwrap_or_default()
        .to_string()
}
