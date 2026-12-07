use super::model::SeatName;
use super::plan_model::{PlanDraft, PlanWay};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::talk::link_service::cleaned_pasted_key;

pub const MOST_PLAN_WAKES_AN_HOUR: i64 = 25;
const ROUTINE_START: &str = "https://api.anthropic.com/v1/claude_code/routines/trig_";
const ROUTINE_END: &str = "/fire";
const LONGEST_ADDRESS: usize = 200;
const NOT_A_ROUTINE: &str = "Paste the scheduled task's API link: it starts https://api.anthropic.com/v1/claude_code/routines/trig_ and ends /fire.";
const NOT_AN_EMAIL: &str = "Give the email address Grok's automation watches.";
const NOT_A_RESEND_KEY: &str = "Paste a Resend API key: it starts re_.";

pub struct CheckedPlan {
    pub way: PlanWay,
    pub address: String,
    pub secret: String,
}

fn invalid(message: &str) -> HouseholdError {
    HouseholdError::Invalid(message.into())
}

fn checked_routine(address: &str) -> HouseholdResult<String> {
    let address = address.trim();
    let trigger = address
        .strip_prefix(ROUTINE_START)
        .and_then(|rest| rest.strip_suffix(ROUTINE_END))
        .ok_or_else(|| invalid(NOT_A_ROUTINE))?;
    let is_plain = !trigger.is_empty()
        && trigger
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    if !is_plain || address.len() > LONGEST_ADDRESS {
        return Err(invalid(NOT_A_ROUTINE));
    }
    Ok(address.to_string())
}

fn checked_email(email: &str) -> HouseholdResult<String> {
    let email = email.trim();
    let parts: Vec<&str> = email.split('@').collect();
    let looks_right = parts.len() == 2
        && !parts[0].is_empty()
        && parts[1].contains('.')
        && !email.chars().any(char::is_whitespace)
        && email.len() <= LONGEST_ADDRESS;
    if !looks_right {
        return Err(invalid(NOT_AN_EMAIL));
    }
    Ok(email.to_string())
}

pub fn checked_plan(seat: SeatName, draft: &PlanDraft) -> HouseholdResult<CheckedPlan> {
    match seat {
        SeatName::Claude => Ok(CheckedPlan {
            way: PlanWay::ClaudePlan,
            address: checked_routine(draft.fire_address.as_deref().unwrap_or_default())?,
            secret: cleaned_pasted_key(draft.fire_token.as_deref(), true)?,
        }),
        SeatName::Grok => {
            let secret = cleaned_pasted_key(draft.resend_key.as_deref(), true)?;
            if !secret.starts_with("re_") {
                return Err(invalid(NOT_A_RESEND_KEY));
            }
            Ok(CheckedPlan {
                way: PlanWay::GrokEmail,
                address: checked_email(draft.email_to.as_deref().unwrap_or_default())?,
                secret,
            })
        }
    }
}

pub fn what_it_wakes(way: PlanWay, address: &str) -> String {
    match way {
        PlanWay::ClaudePlan => {
            let trigger = address
                .trim_end_matches(ROUTINE_END)
                .rsplit('/')
                .next()
                .unwrap_or_default();
            format!("Claude scheduled task {trigger}")
        }
        PlanWay::GrokEmail => format!("Grok automation watching {address}"),
    }
}

pub fn plan_name(way: PlanWay, owner: &str) -> String {
    match way {
        PlanWay::ClaudePlan => format!("{owner}'s Claude plan"),
        PlanWay::GrokEmail => format!("{owner}'s SuperGrok plan"),
    }
}
