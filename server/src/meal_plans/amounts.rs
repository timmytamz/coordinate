use super::names::singular;
use crate::platform::errors::{HouseholdResult, invalid};

const GRAMS: &str = "g";
const MILLILITRES: &str = "ml";
const COUNTED: &str = "";
const ROUNDING: f64 = 1000.0;
const NOT_AN_AMOUNT: &str = "Type an amount above 0, like 1 or 0.5 for half";
pub const AMOUNT_WHEN_NOT_SAID: f64 = 1.0;

struct Measure {
    kind: String,
    size: f64,
}

fn measure_of(unit: &str) -> Measure {
    let unit = unit.trim().to_lowercase();
    let (kind, size) = match unit.as_str() {
        "g" | "gram" | "grams" => (GRAMS, 1.0),
        "kg" | "kgs" | "kilo" | "kilos" | "kilogram" | "kilograms" => (GRAMS, 1000.0),
        "ml" | "millilitre" | "millilitres" | "milliliter" | "milliliters" => (MILLILITRES, 1.0),
        "l" | "litre" | "litres" | "liter" | "liters" => (MILLILITRES, 1000.0),
        "" | "x" | "each" | "pc" | "pcs" | "piece" | "pieces" | "whole" => (COUNTED, 1.0),
        other => {
            return Measure {
                kind: singular(other),
                size: 1.0,
            };
        }
    };
    Measure {
        kind: kind.to_string(),
        size,
    }
}

pub fn can_compare(first_unit: &str, second_unit: &str) -> bool {
    measure_of(first_unit).kind == measure_of(second_unit).kind
}

pub fn unit_kind(unit: &str) -> String {
    measure_of(unit).kind
}

pub fn convert(quantity: f64, from_unit: &str, to_unit: &str) -> Option<f64> {
    let from = measure_of(from_unit);
    let to = measure_of(to_unit);
    (from.kind == to.kind).then(|| rounded(quantity * from.size / to.size))
}

pub fn buyable(quantity: f64, unit: &str) -> f64 {
    let kind = measure_of(unit).kind;
    if kind == GRAMS || kind == MILLILITRES {
        return rounded(quantity);
    }
    rounded(quantity).ceil()
}

pub fn rounded(quantity: f64) -> f64 {
    (quantity * ROUNDING).round() / ROUNDING
}

pub fn describe(quantity: f64, unit: &str) -> String {
    let number = format!("{}", rounded(quantity));
    match unit.trim() {
        "" => number,
        unit => format!("{number} {unit}"),
    }
}

pub fn checked_amount(quantity: Option<f64>) -> HouseholdResult<()> {
    match quantity {
        Some(amount) if amount < 0.0 || !amount.is_finite() => {
            invalid("An amount can't be below zero")
        }
        _ => Ok(()),
    }
}

pub fn amount_when_not_said() -> f64 {
    AMOUNT_WHEN_NOT_SAID
}

pub fn required_amount(quantity: f64) -> HouseholdResult<f64> {
    if quantity > 0.0 && quantity.is_finite() {
        return Ok(quantity);
    }
    invalid(NOT_AN_AMOUNT)
}
