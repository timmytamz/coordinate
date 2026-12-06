use super::aisle_words::AISLE_WORDS;
use super::aisles::Aisle;
use crate::meal_plans::names::singular;

fn plain_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(singular)
        .collect()
}

fn contains_run(words: &[String], run: &[String]) -> bool {
    !run.is_empty() && words.windows(run.len()).any(|window| window == run)
}

pub fn guess_aisle(name: &str) -> Aisle {
    let words = plain_words(name);
    let mut best: Option<(usize, Aisle)> = None;
    for (aisle, keywords) in AISLE_WORDS {
        for keyword in *keywords {
            let run = plain_words(keyword);
            let is_longer = best.is_none_or(|(length, _)| run.len() > length);
            if is_longer && contains_run(&words, &run) {
                best = Some((run.len(), *aisle));
            }
        }
    }
    best.map_or(Aisle::Other, |(_, aisle)| aisle)
}
