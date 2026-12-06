use super::matching::SearchQuery;
use super::model::{Candidate, SearchResult};

pub const MOST_RESULTS: usize = 30;

pub fn best_matches(query: &SearchQuery, candidates: Vec<Candidate>) -> Vec<SearchResult> {
    let mut found: Vec<(f32, SearchResult)> = candidates
        .into_iter()
        .filter_map(|candidate| {
            let found = query.match_with(&candidate.title)?;
            Some((found.score, result_for(candidate, found.closeness)))
        })
        .collect();
    found.sort_by(|(first_score, first), (second_score, second)| {
        second_score
            .total_cmp(first_score)
            .then(first.title.len().cmp(&second.title.len()))
            .then(first.title.cmp(&second.title))
    });
    found
        .into_iter()
        .take(MOST_RESULTS)
        .map(|(_, result)| result)
        .collect()
}

fn result_for(candidate: Candidate, closeness: super::model::Closeness) -> SearchResult {
    SearchResult {
        kind: candidate.kind,
        id: candidate.id,
        title: candidate.title,
        detail: candidate.detail,
        parent_id: candidate.parent_id,
        closeness,
    }
}

#[cfg(test)]
mod tests {
    use super::{MOST_RESULTS, best_matches};
    use crate::search::matching::SearchQuery;
    use crate::search::model::{Candidate, SearchKind};

    fn food(name: &str) -> Candidate {
        Candidate {
            kind: SearchKind::Item,
            id: name.to_lowercase(),
            title: name.to_string(),
            detail: "Fridge · 1".to_string(),
            parent_id: None,
        }
    }

    fn titles_found(query: &str, names: &[&str]) -> Vec<String> {
        let query = SearchQuery::new(query).expect("a query with words");
        best_matches(&query, names.iter().map(|name| food(name)).collect())
            .into_iter()
            .map(|result| result.title)
            .collect()
    }

    #[test]
    fn exact_matches_come_before_close_ones_and_typos_come_last() {
        assert_eq!(
            titles_found("lemon", &["Lemon tart", "Lemno", "Lemons"]),
            vec!["Lemons", "Lemon tart", "Lemno"]
        );
    }

    #[test]
    fn things_that_do_not_match_are_left_out() {
        assert_eq!(titles_found("milk", &["Bread", "Milk"]), vec!["Milk"]);
    }

    #[test]
    fn equally_close_matches_go_shortest_name_first() {
        assert_eq!(
            titles_found("ch", &["Chocolate", "Chips", "Cheddar"]),
            vec!["Chips", "Cheddar", "Chocolate"]
        );
    }

    #[test]
    fn a_huge_household_still_returns_a_short_list() {
        let names: Vec<String> = (1..=100).map(|number| format!("Jar {number}")).collect();
        let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();

        assert_eq!(titles_found("jar", &name_refs).len(), MOST_RESULTS);
    }
}
