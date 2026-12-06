use super::synonyms::canonical_phrase_for;

const PLURAL_ES_ENDINGS: [&str; 4] = ["sses", "shes", "ches", "xes"];
const SHORTEST_WORD_LOSING_A_SOFT_E: usize = 5;

pub fn search_words(text: &str) -> Vec<String> {
    plain_letters(text)
        .split_whitespace()
        .map(singular)
        .collect()
}

pub fn food_key(name: &str) -> String {
    canonical_phrase_for(&search_words(name).join(" "))
}

pub fn singular(word: &str) -> String {
    same_ending_for_every_form(&without_plural_ending(word))
}

fn without_plural_ending(word: &str) -> String {
    if let Some(stem) = word.strip_suffix("oes") {
        return format!("{stem}o");
    }
    if let Some(stem) = word.strip_suffix("ies").filter(|stem| stem.len() > 1) {
        return format!("{stem}y");
    }
    if PLURAL_ES_ENDINGS
        .iter()
        .any(|ending| word.ends_with(ending))
    {
        return word[..word.len() - 2].to_string();
    }
    match word.strip_suffix('s') {
        Some(stem) if stem.len() > 2 && !stem.ends_with('s') && !stem.ends_with('u') => {
            stem.to_string()
        }
        _ => word.to_string(),
    }
}

fn same_ending_for_every_form(word: &str) -> String {
    let soft_e_ending = ["che", "she", "se", "ze", "xe"]
        .iter()
        .any(|ending| word.ends_with(ending));
    if soft_e_ending && word.len() >= SHORTEST_WORD_LOSING_A_SOFT_E {
        return word[..word.len() - 1].to_string();
    }
    let y_or_ie = word.strip_suffix("ie").or_else(|| word.strip_suffix('y'));
    match y_or_ie {
        Some(stem) if stem.len() > 2 => format!("{stem}i"),
        _ => word.to_string(),
    }
}

fn plain_letters(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(without_accent)
        .map(|letter| {
            if letter.is_alphanumeric() {
                letter
            } else {
                ' '
            }
        })
        .collect()
}

fn without_accent(letter: char) -> char {
    match letter {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        _ => letter,
    }
}

#[cfg(test)]
mod tests {
    use super::{food_key, search_words, singular};

    #[test]
    fn plural_and_single_forms_read_the_same() {
        assert_eq!(
            [
                "lemons", "tomatoes", "berries", "peaches", "boxes", "cheeses", "quiches",
                "cookies", "chillies", "sizes", "houses"
            ]
            .map(singular),
            [
                "lemon", "tomato", "berry", "peach", "box", "cheese", "quiche", "cookie", "chilli",
                "size", "house"
            ]
            .map(singular)
        );
    }

    #[test]
    fn words_that_only_look_plural_stay_as_they_are() {
        assert_eq!(
            ["glass", "hummus", "bus"].map(singular),
            ["glass", "hummus", "bus"].map(String::from)
        );
    }

    #[test]
    fn search_words_ignore_capitals_punctuation_and_accents() {
        assert_eq!(
            search_words("  Jalapeño-Chillies, (Woolworths)!"),
            ["jalapeno", "chilli", "woolworth"].map(singular)
        );
    }

    #[test]
    fn blank_text_has_no_search_words() {
        assert!(search_words("  -- ").is_empty());
    }

    #[test]
    fn the_same_food_gets_the_same_key_whatever_it_is_called() {
        assert_eq!(food_key("Red bell peppers"), food_key("red capsicum"));
    }

    #[test]
    fn quiches_and_a_quiche_are_the_same_food() {
        assert_eq!(food_key("Quiches"), food_key("quiche"));
    }

    #[test]
    fn plurals_and_capitals_share_a_food_key() {
        assert_eq!(food_key("Lemons"), food_key("lemon"));
    }

    #[test]
    fn different_foods_keep_different_keys() {
        assert_ne!(food_key("peas"), food_key("pear"));
    }
}
