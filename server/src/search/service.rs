use super::candidates::{
    chore_candidate, item_candidate, meal_plan_candidates, note_candidate, person_candidate,
    shopping_candidate,
};
use super::matching::SearchQuery;
use super::model::{Candidate, SearchKind, SearchRequest, SearchResult};
use super::ranking::best_matches;
use crate::chores::requests::DayRange;
use crate::household::Household;
use crate::platform::errors::{HouseholdResult, invalid};

const BLANK_SEARCH: &str = "Type something to search for.";

impl Household {
    pub async fn search(&self, request: SearchRequest) -> HouseholdResult<Vec<SearchResult>> {
        let Some(query) = SearchQuery::new(&request.query) else {
            return invalid(BLANK_SEARCH);
        };
        let wanted = |kind: SearchKind| request.kinds.is_empty() || request.kinds.contains(&kind);
        let mut candidates = self.search_candidates(&wanted).await?;
        candidates.retain(|candidate| wanted(candidate.kind));
        Ok(best_matches(&query, candidates))
    }

    async fn search_candidates(
        &self,
        wanted: &impl Fn(SearchKind) -> bool,
    ) -> HouseholdResult<Vec<Candidate>> {
        let mut candidates = Vec::new();
        if wanted(SearchKind::Item) {
            candidates.extend(self.every_item().await?.iter().map(item_candidate));
        }
        if wanted(SearchKind::Shopping) {
            candidates.extend(self.shopping_list().await?.iter().map(shopping_candidate));
        }
        let people = self.members().await?;
        if wanted(SearchKind::Chore) {
            let chores = self.chores(DayRange::default()).await?;
            candidates.extend(chores.iter().map(|chore| chore_candidate(chore, &people)));
        }
        if wanted(SearchKind::MealPlan) || wanted(SearchKind::Meal) {
            candidates.extend(
                self.every_meal_plan()
                    .await?
                    .iter()
                    .flat_map(meal_plan_candidates),
            );
        }
        if wanted(SearchKind::Note) {
            candidates.extend(self.notes().await?.iter().map(note_candidate));
        }
        if wanted(SearchKind::Person) {
            candidates.extend(people.iter().map(person_candidate));
        }
        Ok(candidates)
    }
}
