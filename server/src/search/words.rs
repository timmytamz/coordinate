use super::synonyms::canonical_phrase_for;

const PLURAL_ES_ENDINGS: [&str; 5] = ["sses", "shes", "ches", "xes", "zes"];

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
    fn plural_food_names_become_singular() {
        assert_eq!(
            [
                "lemons", "tomatoes", "berries", "peaches", "boxes", "cheeses"
            ]
            .map(singular),
            ["lemon", "tomato", "berry", "peach", "box", "cheese"].map(String::from)
        );
    }

    #[test]
    fn words_that_only_look_plural_stay_as_they_are() {
        assert_eq!(
            ["glass", "hummus", "bus", "peas"].map(singular),
            ["glass", "hummus", "bus", "pea"].map(String::from)
        );
    }

    #[test]
    fn search_words_ignore_capitals_punctuation_and_accents() {
        assert_eq!(
            search_words("  Jalapeño-Chillies, (Woolworths)!"),
            ["jalapeno", "chilly", "woolworth"].map(String::from)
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
    fn plurals_and_capitals_share_a_food_key() {
        assert_eq!(food_key("Lemons"), food_key("lemon"));
    }

    #[test]
    fn different_foods_keep_different_keys() {
        assert_ne!(food_key("peas"), food_key("pear"));
    }
}
