use std::sync::LazyLock;

use super::words::search_words;

const FOOD_AND_HOUSEHOLD_SYNONYMS: &[&[&str]] = &[
    &["capsicum", "bell pepper", "sweet pepper"],
    &["coriander", "cilantro"],
    &["zucchini", "courgette"],
    &["eggplant", "aubergine"],
    &["rocket", "arugula"],
    &["spring onion", "scallion", "green onion"],
    &["prawn", "shrimp"],
    &["beef mince", "ground beef", "minced beef"],
    &["cornflour", "cornstarch"],
    &["icing sugar", "powdered sugar", "confectioners sugar"],
    &["biscuit", "cookie"],
    &["beetroot", "beet"],
    &["snow pea", "mangetout"],
    &["chickpea", "garbanzo"],
    &["rockmelon", "cantaloupe"],
    &["silverbeet", "swiss chard", "chard"],
    &["bicarb soda", "baking soda", "bicarbonate of soda"],
    &["plain flour", "all purpose flour"],
    &["self raising flour", "self rising flour"],
    &["thickened cream", "heavy cream"],
    &["cling wrap", "glad wrap", "plastic wrap"],
    &["paper towel", "kitchen roll"],
    &["dishwashing liquid", "dish soap", "washing up liquid"],
    &["toilet paper", "toilet roll"],
];

static SYNONYMS_AS_SEARCH_READS_THEM: LazyLock<Vec<Vec<String>>> = LazyLock::new(|| {
    FOOD_AND_HOUSEHOLD_SYNONYMS
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|name| search_words(name).join(" "))
                .collect()
        })
        .collect()
});

pub fn canonical_phrase_for(phrase_words: &str) -> String {
    let mut words = format!(" {phrase_words} ");
    for group in SYNONYMS_AS_SEARCH_READS_THEM.iter() {
        for other_name in &group[1..] {
            words = words.replace(&format!(" {other_name} "), &format!(" {} ", group[0]));
        }
    }
    words.trim().to_string()
}

pub fn every_name_for(phrase_words: &str) -> Vec<String> {
    let padded = format!(" {phrase_words} ");
    SYNONYMS_AS_SEARCH_READS_THEM
        .iter()
        .filter(|group| {
            group
                .iter()
                .any(|name| padded.contains(&format!(" {name} ")))
        })
        .flat_map(|group| group.iter().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{canonical_phrase_for, every_name_for};
    use crate::search::words::search_words;

    #[test]
    fn another_name_is_swapped_for_the_first_name_in_its_group() {
        assert_eq!(
            canonical_phrase_for(&search_words("red bell pepper").join(" ")),
            search_words("red capsicum").join(" ")
        );
    }

    #[test]
    fn a_name_without_other_names_stays_as_it_is() {
        assert_eq!(canonical_phrase_for("lemon"), "lemon");
    }

    #[test]
    fn a_food_brings_every_other_name_for_it() {
        assert_eq!(
            every_name_for(&search_words("fresh coriander").join(" ")),
            search_words("coriander cilantro")
        );
    }
}
