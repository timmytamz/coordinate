use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BigAction {
    pub kind: String,
    pub details: String,
    pub to_do: String,
    pub words: String,
    pub cannot_be_undone: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AskState {
    Waiting,
    Allowed,
    Done,
    SaidNo,
    TakenBack,
    RanOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Allowed,
    SaidNo,
    TakenBack,
}

#[derive(Debug, Clone)]
pub struct StoredAsk {
    pub id: String,
    pub agent: Option<String>,
    pub to_do: String,
    pub words: String,
    pub cannot_be_undone: bool,
    pub asked_at: NaiveDateTime,
    pub answer: Option<Answer>,
    pub answered_at: Option<NaiveDateTime>,
    pub used_at: Option<NaiveDateTime>,
}

pub struct NewAsk<'ask> {
    pub id: &'ask str,
    pub household_id: &'ask str,
    pub member_id: &'ask str,
    pub agent: Option<&'ask str>,
    pub action: &'ask BigAction,
    pub details_fingerprint: &'ask str,
    pub asked_at: NaiveDateTime,
}

pub struct AskKey<'ask> {
    pub household_id: &'ask str,
    pub member_id: &'ask str,
    pub kind: &'ask str,
    pub details_fingerprint: &'ask str,
}

#[derive(Debug, Clone, Serialize)]
pub struct AskView {
    pub id: String,
    pub agent: Option<String>,
    pub wants: String,
    pub question: String,
    pub words: String,
    pub cannot_be_undone: bool,
    pub state: AskState,
    pub asked_at: NaiveDateTime,
    pub answered_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AsksView {
    pub asks: Vec<AskView>,
}
