use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    Item,
    Shopping,
    Chore,
    MealPlan,
    Meal,
    Note,
    Person,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Closeness {
    Exact,
    Close,
    Fuzzy,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WordMatch {
    pub closeness: Closeness,
    pub score: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub kind: SearchKind,
    pub id: String,
    pub title: String,
    pub detail: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub kind: SearchKind,
    pub id: String,
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub closeness: Closeness,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default)]
    pub kinds: Vec<SearchKind>,
}
