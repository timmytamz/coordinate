use chrono::NaiveTime;

use super::model::{Trip, TripPerson};
use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::text::cleaned_message;

const LONGEST_NAME: usize = 120;
const LONGEST_DETAIL: usize = 500;
const MOST_ENTRIES_IN_A_LIST: usize = 300;
const BIGGEST_AMOUNT_IN_DOLLARS: f64 = 1_000_000.0;
const CENTS_IN_A_DOLLAR: f64 = 100.0;

pub fn short_text(text: &str) -> HouseholdResult<String> {
    cleaned_message(text, LONGEST_NAME, "Keep it under 120 characters.")
}

pub fn optional_detail(text: Option<String>) -> HouseholdResult<Option<String>> {
    match text.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(detail) => {
            cleaned_message(detail, LONGEST_DETAIL, "Keep it under 500 characters.").map(Some)
        }
    }
}

pub fn cents_from(amount: f64) -> HouseholdResult<i64> {
    if !amount.is_finite() || amount <= 0.0 || amount > BIGGEST_AMOUNT_IN_DOLLARS {
        return invalid("Give an amount more than $0 and up to $1,000,000.");
    }
    Ok((amount * CENTS_IN_A_DOLLAR).round() as i64)
}

pub fn clock_time(time: Option<String>) -> HouseholdResult<Option<String>> {
    match time.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(typed) => NaiveTime::parse_from_str(typed, "%H:%M")
            .map(|time| Some(time.format("%H:%M").to_string()))
            .or_else(|_| invalid("Give the time as 24-hour HH:MM, like 19:30.")),
    }
}

pub fn room_for_one_more(count: usize) -> HouseholdResult<()> {
    if count >= MOST_ENTRIES_IN_A_LIST {
        return invalid("That list is full. Remove something first.");
    }
    Ok(())
}

pub fn dates_in_order(trip: &Trip) -> HouseholdResult<()> {
    if trip
        .ends_on
        .is_some_and(|last_day| last_day < trip.starts_on)
    {
        return invalid("The trip can't end before it starts.");
    }
    Ok(())
}

pub fn person_on_trip(people: &[TripPerson], named: &str) -> HouseholdResult<String> {
    let wanted = named.trim();
    people
        .iter()
        .find(|person| person.id == wanted)
        .or_else(|| {
            people
                .iter()
                .find(|person| person.name.eq_ignore_ascii_case(wanted))
        })
        .map(|person| person.id.clone())
        .map_or_else(|| invalid(format!("{wanted} isn't on this trip.")), Ok)
}
