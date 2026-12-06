use super::amounts::{convert, rounded, unit_kind};
use super::names::is_same_food;
use super::requests::NeedDraft;

fn same_need(first: &NeedDraft, second: &NeedDraft) -> bool {
    is_same_food(&first.name, &second.name) && unit_kind(&first.unit) == unit_kind(&second.unit)
}

pub fn merged_needs(needs: &[NeedDraft]) -> Vec<NeedDraft> {
    let mut merged: Vec<NeedDraft> = Vec::with_capacity(needs.len());
    for need in needs {
        match merged.iter_mut().find(|earlier| same_need(earlier, need)) {
            Some(earlier) => {
                earlier.quantity = earlier.quantity.zip(need.quantity).map(|(sum, more)| {
                    rounded(sum + convert(more, &need.unit, &earlier.unit).unwrap_or(more))
                });
                earlier.estimated_cost = match (earlier.estimated_cost, need.estimated_cost) {
                    (Some(sum), Some(more)) => Some(rounded(sum + more)),
                    (sum, more) => sum.or(more),
                };
            }
            None => merged.push(need.clone()),
        }
    }
    merged
}
