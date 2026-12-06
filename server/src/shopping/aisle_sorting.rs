use std::collections::HashMap;

use super::aisles::{Aisle, guess_aisle};
use super::model::{AisleGroup, ShoppingEntry};
use crate::meal_plans::names::food_key;

pub type RememberedAisles = HashMap<String, Aisle>;

pub fn remembered_aisles(every_entry: &[ShoppingEntry]) -> RememberedAisles {
    every_entry
        .iter()
        .filter(|entry| entry.aisle_chosen)
        .filter_map(|entry| entry.aisle.map(|aisle| (food_key(&entry.name), aisle)))
        .collect()
}

pub fn placed_in_aisle(mut entry: ShoppingEntry, remembered: &RememberedAisles) -> ShoppingEntry {
    if !entry.aisle_chosen {
        let aisle = remembered
            .get(&food_key(&entry.name))
            .copied()
            .unwrap_or_else(|| guess_aisle(&entry.name));
        entry.aisle = Some(aisle);
    }
    entry
}

fn aisle_of(entry: &ShoppingEntry) -> Aisle {
    entry.aisle.unwrap_or(Aisle::Other)
}

pub fn in_store_order(mut entries: Vec<ShoppingEntry>) -> Vec<ShoppingEntry> {
    entries.sort_by_key(aisle_of);
    entries
}

pub fn grouped_by_aisle(entries: Vec<ShoppingEntry>) -> Vec<AisleGroup> {
    let mut groups: Vec<AisleGroup> = Vec::new();
    for entry in in_store_order(entries) {
        let aisle = aisle_of(&entry);
        match groups.last_mut() {
            Some(group) if group.aisle == aisle => group.entries.push(entry),
            _ => groups.push(AisleGroup {
                aisle,
                name: aisle.name(),
                entries: vec![entry],
            }),
        }
    }
    groups
}
