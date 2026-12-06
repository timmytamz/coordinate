use super::amounts::{buyable, can_compare, convert, rounded};
use super::names::is_same_food;
use crate::inventory::model::Item;
use crate::reservations::claims::known_amount_held;
use crate::reservations::model::Claim;

#[derive(Debug, Clone)]
pub struct StockLine {
    pub item_id: String,
    pub name: String,
    pub quantity: f64,
    pub unit: String,
    pub saved: f64,
    pub is_held_without_amount: bool,
}

impl StockLine {
    pub fn new(item: &Item, claims: Vec<Claim>) -> StockLine {
        StockLine {
            item_id: item.id.clone(),
            name: item.name.clone(),
            quantity: item.quantity,
            unit: item.unit.clone(),
            saved: rounded(known_amount_held(&claims)),
            is_held_without_amount: claims.iter().any(Claim::is_unknown_amount_held_by_a_person),
        }
    }

    pub fn free(&self) -> f64 {
        rounded(self.quantity - self.saved).max(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct Need {
    pub name: String,
    pub quantity: Option<f64>,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cover {
    AtHome {
        item_id: String,
        taken: Option<f64>,
    },
    PartlyAtHome {
        item_id: String,
        taken: f64,
        short_by: f64,
    },
    AmountUnclear {
        item_id: String,
    },
    AskFirst {
        item_id: String,
    },
    Missing {
        short_by: Option<f64>,
    },
}

pub fn cover(need: &Need, stock: &mut [StockLine]) -> Cover {
    let mut ask_first_item = None;
    let mut unclear_item = None;
    let same_food = stock
        .iter_mut()
        .filter(|line| is_same_food(&line.name, &need.name) && line.free() > 0.0);
    for line in same_food {
        if line.is_held_without_amount {
            ask_first_item.get_or_insert_with(|| line.item_id.clone());
            continue;
        }
        let Some(quantity) = need.quantity else {
            return Cover::AtHome {
                item_id: line.item_id.clone(),
                taken: None,
            };
        };
        if !can_compare(&line.unit, &need.unit) {
            unclear_item.get_or_insert_with(|| line.item_id.clone());
            continue;
        }
        return take_from(line, need, quantity);
    }
    match (ask_first_item, unclear_item) {
        (Some(item_id), _) => Cover::AskFirst { item_id },
        (None, Some(item_id)) => Cover::AmountUnclear { item_id },
        (None, None) => Cover::Missing {
            short_by: need.quantity.map(|quantity| buyable(quantity, &need.unit)),
        },
    }
}

fn take_from(line: &mut StockLine, need: &Need, quantity: f64) -> Cover {
    let wanted = convert(quantity, &need.unit, &line.unit).unwrap_or(quantity);
    let taken = wanted.min(line.free());
    line.saved = rounded(line.saved + taken);
    let missing_in_item_unit = rounded(wanted - taken);
    if missing_in_item_unit <= 0.0 {
        return Cover::AtHome {
            item_id: line.item_id.clone(),
            taken: Some(taken),
        };
    }
    Cover::PartlyAtHome {
        item_id: line.item_id.clone(),
        taken,
        short_by: buyable(
            convert(missing_in_item_unit, &line.unit, &need.unit).unwrap_or(missing_in_item_unit),
            &need.unit,
        ),
    }
}
