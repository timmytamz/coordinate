use chrono::{Duration, NaiveDateTime};

use super::model::{Answer, AskState, AskView, StoredAsk};

pub const WAITS_FOR_HOURS: i64 = 24;
pub const ALLOWED_FOR_MINUTES: i64 = 30;
pub const NO_STANDS_FOR_MINUTES: i64 = 60;
pub const MOST_WAITING_PER_PERSON: i64 = 5;
pub const KEPT_FOR_DAYS: i64 = 30;
const AN_UNNAMED_AI: &str = "your AI";

pub fn waiting_since(now: NaiveDateTime) -> NaiveDateTime {
    now - Duration::hours(WAITS_FOR_HOURS)
}

pub fn allowed_since(now: NaiveDateTime) -> NaiveDateTime {
    now - Duration::minutes(ALLOWED_FOR_MINUTES)
}

pub fn state_of(ask: &StoredAsk, now: NaiveDateTime) -> AskState {
    match (ask.answer, ask.answered_at) {
        (None, _) if ask.asked_at > waiting_since(now) => AskState::Waiting,
        (Some(Answer::SaidNo), _) => AskState::SaidNo,
        (Some(Answer::TakenBack), _) => AskState::TakenBack,
        (Some(Answer::Allowed), _) if ask.used_at.is_some() => AskState::Done,
        (Some(Answer::Allowed), Some(answered_at)) if answered_at > allowed_since(now) => {
            AskState::Allowed
        }
        _ => AskState::RanOut,
    }
}

pub fn no_still_stands(ask: &StoredAsk, now: NaiveDateTime) -> bool {
    ask.answer == Some(Answer::SaidNo)
        && ask
            .answered_at
            .is_some_and(|answered_at| answered_at > now - Duration::minutes(NO_STANDS_FOR_MINUTES))
}

fn starting_a_sentence(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

pub fn view_of(ask: StoredAsk, now: NaiveDateTime) -> AskView {
    let state = state_of(&ask, now);
    let who = ask.agent.as_deref().unwrap_or(AN_UNNAMED_AI);
    AskView {
        wants: format!("{} wants to {}", starting_a_sentence(who), ask.to_do),
        question: format!("Let {who} {}?", ask.to_do),
        id: ask.id,
        agent: ask.agent,
        words: ask.words,
        cannot_be_undone: ask.cannot_be_undone,
        state,
        asked_at: ask.asked_at,
        answered_at: ask.answered_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked_at_eight(answer: Option<Answer>, answered_at: Option<&str>) -> StoredAsk {
        StoredAsk {
            id: "ask".into(),
            agent: Some("Claude".into()),
            to_do: "delete Our place".into(),
            words: String::new(),
            cannot_be_undone: true,
            asked_at: time("08:00"),
            answer,
            answered_at: answered_at.map(time),
            used_at: None,
        }
    }

    fn time(clock_time: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(&format!("2026-12-05 {clock_time}"), "%Y-%m-%d %H:%M")
            .expect("test time")
    }

    #[test]
    fn an_allowed_ask_can_still_be_used_at_twenty_nine_minutes() {
        let ask = asked_at_eight(Some(Answer::Allowed), Some("09:00"));

        assert_eq!(state_of(&ask, time("09:29")), AskState::Allowed);
    }

    #[test]
    fn an_allowed_ask_has_run_out_at_exactly_thirty_minutes() {
        let ask = asked_at_eight(Some(Answer::Allowed), Some("09:00"));

        assert_eq!(state_of(&ask, time("09:30")), AskState::RanOut);
    }

    #[test]
    fn a_named_ai_is_named_in_the_question() {
        let view = view_of(asked_at_eight(None, None), time("08:05"));

        assert_eq!(
            (view.wants.as_str(), view.question.as_str()),
            (
                "Claude wants to delete Our place",
                "Let Claude delete Our place?"
            )
        );
    }
}
