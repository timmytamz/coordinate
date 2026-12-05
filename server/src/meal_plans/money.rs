use crate::platform::errors::{HouseholdResult, invalid};

const CENTS_IN_A_DOLLAR: f64 = 100.0;

pub fn checked_price(dollars: Option<f64>) -> HouseholdResult<Option<f64>> {
    match dollars {
        Some(amount) if amount < 0.0 || !amount.is_finite() => {
            invalid("A price can't be below zero")
        }
        Some(amount) => Ok(Some(dollars_from_cents(cents_of(amount)))),
        None => Ok(None),
    }
}

pub fn cents_of(dollars: f64) -> i64 {
    (dollars * CENTS_IN_A_DOLLAR).round() as i64
}

pub fn dollars_from_cents(cents: i64) -> f64 {
    cents as f64 / CENTS_IN_A_DOLLAR
}

pub fn total_of(prices: impl Iterator<Item = f64>) -> f64 {
    dollars_from_cents(prices.map(cents_of).sum())
}

pub fn price_label(dollars: f64) -> String {
    format!("${:.2}", dollars)
}
