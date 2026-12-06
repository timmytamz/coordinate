use super::model::{Closeness, WordMatch};
use super::synonyms::every_name_for;
use super::typos::typos_between;
use super::words::{food_key, search_words};

const MOST_WORDS_SEARCHED: usize = 8;
const LONGEST_WORD_SEARCHED: usize = 40;
const SHORTEST_WORD_WITH_TYPOS: usize = 4;
const SHORTEST_WORD_WITH_TWO_TYPOS: usize = 8;
const SHORTEST_WORD_FOUND_INSIDE_ANOTHER: usize = 4;
const SAME_THING_SCORE: f32 = 3.0;
const SAME_WORD_SCORE: f32 = 1.0;
const START_OF_WORD_SCORE: f32 = 0.8;
const INSIDE_WORD_SCORE: f32 = 0.6;
const TYPO_SCORE: f32 = 0.4;
const EXTRA_WORD_PENALTY: f32 = 0.05;

pub struct SearchQuery {
    words: Vec<String>,
    food_key: String,
}

impl SearchQuery {
    pub fn new(text: &str) -> Option<SearchQuery> {
        let words: Vec<String> = search_words(text)
            .into_iter()
            .take(MOST_WORDS_SEARCHED)
            .map(|word| word.chars().take(LONGEST_WORD_SEARCHED).collect())
            .collect();
        if words.is_empty() {
            return None;
        }
        let food_key = food_key(&words.join(" "));
        Some(SearchQuery { words, food_key })
    }

    pub fn match_with(&self, name: &str) -> Option<WordMatch> {
        let name_words = search_words(name);
        if food_key(&name_words.join(" ")) == self.food_key {
            return Some(WordMatch {
                closeness: Closeness::Exact,
                score: SAME_THING_SCORE,
            });
        }
        let words_to_look_in = with_other_names(&name_words);
        let word_matches = self
            .words
            .iter()
            .map(|searched| best_word_match(searched, &words_to_look_in))
            .collect::<Option<Vec<WordMatch>>>()?;
        let extra_words = name_words.len().saturating_sub(self.words.len());
        Some(WordMatch {
            closeness: word_matches.iter().map(|found| found.closeness).max()?,
            score: word_matches.iter().map(|found| found.score).sum::<f32>()
                / word_matches.len() as f32
                - EXTRA_WORD_PENALTY * extra_words as f32,
        })
    }
}

fn with_other_names(name_words: &[String]) -> Vec<String> {
    let other_names = every_name_for(&name_words.join(" "));
    name_words
        .iter()
        .cloned()
        .chain(
            other_names
                .iter()
                .flat_map(|other| other.split_whitespace().map(String::from)),
        )
        .collect()
}

fn best_word_match(searched: &str, words_to_look_in: &[String]) -> Option<WordMatch> {
    words_to_look_in
        .iter()
        .filter_map(|word| word_match(searched, word))
        .max_by(|first, second| first.score.total_cmp(&second.score))
}

fn word_match(searched: &str, word: &str) -> Option<WordMatch> {
    let close = |score| {
        Some(WordMatch {
            closeness: Closeness::Close,
            score,
        })
    };
    if searched == word {
        return close(SAME_WORD_SCORE);
    }
    if word.starts_with(searched) {
        return close(START_OF_WORD_SCORE);
    }
    if searched.chars().count() >= SHORTEST_WORD_FOUND_INSIDE_ANOTHER && word.contains(searched) {
        return close(INSIDE_WORD_SCORE);
    }
    is_a_typo_of(searched, word).then_some(WordMatch {
        closeness: Closeness::Fuzzy,
        score: TYPO_SCORE,
    })
}

fn is_a_typo_of(searched: &str, word: &str) -> bool {
    let searched_length = searched.chars().count();
    let typos_allowed = match searched_length {
        length if length < SHORTEST_WORD_WITH_TYPOS => return false,
        length if length < SHORTEST_WORD_WITH_TWO_TYPOS => 1,
        _ => 2,
    };
    let whole_word = std::iter::once(word.to_string());
    let starts_of_word = (searched_length - 1..=searched_length + 1)
        .filter(|length| *length < word.chars().count())
        .map(|length| word.chars().take(length).collect::<String>());
    whole_word
        .chain(starts_of_word)
        .any(|part| typos_between(searched, &part, typos_allowed).is_some())
}

#[cfg(test)]
mod tests {
    use super::SearchQuery;
    use crate::search::model::Closeness;

    fn closeness(query: &str, name: &str) -> Option<Closeness> {
        SearchQuery::new(query)
            .expect("a query with words")
            .match_with(name)
            .map(|found| found.closeness)
    }

    fn score(query: &str, name: &str) -> f32 {
        SearchQuery::new(query)
            .and_then(|search| search.match_with(name))
            .map_or(0.0, |found| found.score)
    }

    #[test]
    fn a_blank_search_is_not_a_search() {
        assert!(SearchQuery::new("   ").is_none());
    }

    #[test]
    fn plural_and_capitals_still_find_the_exact_thing() {
        assert_eq!(closeness("lemons", "Lemon"), Some(Closeness::Exact));
    }

    #[test]
    fn another_name_for_the_same_food_is_an_exact_match() {
        assert_eq!(closeness("bell pepper", "Capsicum"), Some(Closeness::Exact));
    }

    #[test]
    fn a_word_from_another_name_finds_the_food() {
        assert_eq!(
            closeness("cilantro", "Fresh coriander"),
            Some(Closeness::Close)
        );
    }

    #[test]
    fn the_start_of_a_word_finds_it_while_typing() {
        assert_eq!(closeness("lem", "Lemons"), Some(Closeness::Close));
    }

    #[test]
    fn a_word_inside_a_longer_word_is_found() {
        assert_eq!(closeness("berry", "Strawberries"), Some(Closeness::Close));
    }

    #[test]
    fn cookies_are_found_by_cookie_and_by_their_other_name() {
        assert_eq!(
            (
                closeness("cookie", "Cookies"),
                closeness("cookies", "Biscuits")
            ),
            (Some(Closeness::Exact), Some(Closeness::Exact))
        );
    }

    #[test]
    fn a_typo_still_finds_it() {
        assert_eq!(closeness("lemmon", "Lemons"), Some(Closeness::Fuzzy));
    }

    #[test]
    fn a_typo_while_still_typing_finds_it() {
        assert_eq!(closeness("brocol", "Broccoli"), Some(Closeness::Fuzzy));
    }

    #[test]
    fn a_short_word_has_to_be_spelled_right() {
        assert_eq!(closeness("tae", "Tea"), None);
    }

    #[test]
    fn every_word_searched_for_has_to_be_there() {
        assert_eq!(closeness("red onion", "Onion"), None);
    }

    #[test]
    fn word_order_does_not_matter() {
        assert_eq!(closeness("onion red", "Red onions"), Some(Closeness::Close));
    }

    #[test]
    fn something_unrelated_is_not_found() {
        assert_eq!(closeness("milk", "Bin night"), None);
    }

    #[test]
    fn an_exact_name_scores_above_a_longer_name_that_starts_the_same() {
        assert!(score("milk", "Milk") > score("milk", "Milk chocolate"));
    }

    #[test]
    fn the_start_of_a_word_scores_above_a_typo() {
        assert!(score("lemo", "Lemons") > score("lemmon", "Lemons"));
    }
}
