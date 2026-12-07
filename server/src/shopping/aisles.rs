use serde::{Deserialize, Serialize};

pub use super::aisle_guessing::guess_aisle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aisle {
    FruitVeg,
    Bakery,
    Deli,
    MeatSeafood,
    Pantry,
    Breakfast,
    Snacks,
    Drinks,
    HealthBeauty,
    Baby,
    Cleaning,
    Pets,
    DairyEggs,
    Frozen,
    Other,
}

#[derive(Debug, Clone, Serialize)]
pub struct AisleName {
    pub aisle: Aisle,
    pub name: &'static str,
}

impl Aisle {
    pub const IN_STORE_ORDER: [Aisle; 15] = [
        Aisle::FruitVeg,
        Aisle::Bakery,
        Aisle::Deli,
        Aisle::MeatSeafood,
        Aisle::Pantry,
        Aisle::Breakfast,
        Aisle::Snacks,
        Aisle::Drinks,
        Aisle::HealthBeauty,
        Aisle::Baby,
        Aisle::Cleaning,
        Aisle::Pets,
        Aisle::DairyEggs,
        Aisle::Frozen,
        Aisle::Other,
    ];

    pub const CHOICES: [&'static str; 15] = [
        "fruit_veg",
        "bakery",
        "deli",
        "meat_seafood",
        "pantry",
        "breakfast",
        "snacks",
        "drinks",
        "health_beauty",
        "baby",
        "cleaning",
        "pets",
        "dairy_eggs",
        "frozen",
        "other",
    ];

    pub fn name(self) -> &'static str {
        match self {
            Aisle::FruitVeg => "Fruit & veg",
            Aisle::Bakery => "Bakery",
            Aisle::Deli => "Deli",
            Aisle::MeatSeafood => "Meat & seafood",
            Aisle::Pantry => "Pantry",
            Aisle::Breakfast => "Breakfast & spreads",
            Aisle::Snacks => "Snacks & sweets",
            Aisle::Drinks => "Drinks",
            Aisle::HealthBeauty => "Health & beauty",
            Aisle::Baby => "Baby",
            Aisle::Cleaning => "Cleaning & household",
            Aisle::Pets => "Pets",
            Aisle::DairyEggs => "Dairy & eggs",
            Aisle::Frozen => "Frozen",
            Aisle::Other => "Other",
        }
    }

    pub fn every_aisle_named() -> Vec<AisleName> {
        Aisle::IN_STORE_ORDER
            .iter()
            .map(|aisle| AisleName {
                aisle: *aisle,
                name: aisle.name(),
            })
            .collect()
    }
}
