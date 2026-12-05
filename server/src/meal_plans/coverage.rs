use super::amounts::{can_compare, convert, rounded};
use super::names::is_same_food;

#[derive(Debug, Clone)]
pub struct StockLine {
    pub item_id: String,
    pub name: String,
    pub quantity: f64,
    pub unit: String,
    pub saved: f64,
}

impl StockLine {
    fn free(&self) -> f64 {
        rounded(self.quantity - self.saved)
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
    Missing {
        short_by: Option<f64>,
    },
}

pub fn cover(need: &Need, stock: &mut [StockLine]) -> Cover {
    let mut same_food = stock
        .iter_mut()
        .filter(|line| is_same_food(&line.name, &need.name) && line.free() > 0.0)
        .peekable();
    let Some(quantity) = need.quantity else {
        return match same_food.next() {
            Some(line) => Cover::AtHome {
                item_id: line.item_id.clone(),
                taken: None,
            },
            None => Cover::Missing { short_by: None },
        };
    };
    let mut unclear_item = None;
    for line in same_food {
        if !can_compare(&line.unit, &need.unit) {
            unclear_item.get_or_insert_with(|| line.item_id.clone());
            continue;
        }
        return take_from(line, need, quantity);
    }
    match unclear_item {
        Some(item_id) => Cover::AmountUnclear { item_id },
        None => Cover::Missing {
            short_by: Some(quantity),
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
        short_by: convert(missing_in_item_unit, &line.unit, &need.unit)
            .unwrap_or(missing_in_item_unit),
    }
}
