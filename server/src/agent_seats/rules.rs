use super::model::{SeatChange, StoredSeat};
use super::plan_model::StoredPlan;
use crate::members::model::{Actor, Role};
use crate::platform::errors::{HouseholdError, HouseholdResult};

pub const MOST_AGENT_REPLIES_IN_A_ROW: usize = 6;
pub const STARTING_DAILY_LIMIT_US_DOLLARS: f64 = 1.0;
const HIGHEST_DAILY_LIMIT_US_DOLLARS: f64 = 50.0;
const LONGEST_MODEL: usize = 120;
const NOT_YOURS: &str =
    "Only the person whose key it is, or an owner, can change this agent. Anyone can pause it.";

pub fn checked_limit(us_dollars: f64) -> HouseholdResult<f64> {
    if !(us_dollars > 0.0 && us_dollars <= HIGHEST_DAILY_LIMIT_US_DOLLARS) {
        return Err(HouseholdError::Invalid(
            "Pick a daily limit between US$0.01 and US$50.".into(),
        ));
    }
    Ok(us_dollars)
}

pub fn checked_model(model: &str) -> HouseholdResult<String> {
    let model = model.trim();
    if model.is_empty() || model.len() > LONGEST_MODEL || model.contains(char::is_whitespace) {
        return Err(HouseholdError::Invalid(
            "Pick a model from the list, or type its exact name.".into(),
        ));
    }
    Ok(model.to_string())
}

pub fn is_only_a_pause(change: &SeatChange) -> bool {
    change.is_paused == Some(true)
        && change.model.is_none()
        && change.daily_limit_us_dollars.is_none()
}

pub fn may_change(actor: &Actor, seat: &StoredSeat) -> HouseholdResult<()> {
    may_change_what(actor, &seat.member_id)
}

pub fn may_change_plan(actor: &Actor, plan: &StoredPlan) -> HouseholdResult<()> {
    may_change_what(actor, &plan.member_id)
}

fn may_change_what(actor: &Actor, owner_id: &str) -> HouseholdResult<()> {
    if actor.member.id == owner_id || actor.member.role == Role::Owner {
        return Ok(());
    }
    Err(HouseholdError::Forbidden(NOT_YOURS.into()))
}

pub fn mentions_of(text: &str, agent: &str) -> bool {
    let wanted = format!("@{}", agent.to_lowercase());
    let lowered = text.to_lowercase();
    lowered.match_indices(&wanted).any(|(start, _)| {
        lowered[start + wanted.len()..]
            .chars()
            .next()
            .is_none_or(|next| !next.is_alphanumeric())
    })
}
