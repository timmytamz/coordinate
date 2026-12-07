use super::model::HelpTopic;

const MOST_MATCHES: usize = 3;
const SHORTEST_USEFUL_WORD: usize = 3;
const WORDS_THAT_MATCH_EVERYTHING: [&str; 12] = [
    "how",
    "the",
    "and",
    "can",
    "what",
    "with",
    "for",
    "you",
    "use",
    "coordinate",
    "does",
    "into",
];

fn useful_words(question: &str) -> Vec<String> {
    question
        .to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| word.len() >= SHORTEST_USEFUL_WORD)
        .filter(|word| !WORDS_THAT_MATCH_EVERYTHING.contains(word))
        .map(String::from)
        .collect()
}

fn word_stem(word: &str) -> &str {
    word.strip_suffix('s').unwrap_or(word)
}

fn score(topic: &HelpTopic, words: &[String]) -> usize {
    let title = topic.title.to_lowercase();
    let body = format!("{} {}", topic.summary, topic.steps.join(" ")).to_lowercase();
    words
        .iter()
        .map(|word| {
            let stem = word_stem(word);
            let in_title = if title.contains(stem) { 3 } else { 0 };
            let in_body = usize::from(body.contains(stem));
            in_title + in_body
        })
        .sum()
}

pub fn find_topics(topics: &[HelpTopic], question: &str) -> Vec<HelpTopic> {
    let words = useful_words(question);
    let mut scored: Vec<(usize, &HelpTopic)> = topics
        .iter()
        .map(|topic| (score(topic, &words), topic))
        .filter(|(points, _)| *points > 0)
        .collect();
    scored.sort_by_key(|(points, _)| std::cmp::Reverse(*points));
    scored
        .into_iter()
        .take(MOST_MATCHES)
        .map(|(_, topic)| topic.clone())
        .collect()
}
