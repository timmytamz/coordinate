use crate::platform::errors::{HouseholdResult, invalid};

use super::model::{StatusFilter, TriageStatus};

pub const MOST_TAGS: usize = 10;
pub const LONGEST_TAG_CHARACTERS: usize = 30;
pub const LONGEST_SEARCH_CHARACTERS: usize = 100;

pub fn stored_status(status: TriageStatus) -> &'static str {
    match status {
        TriageStatus::New => "new",
        TriageStatus::Looking => "looking",
        TriageStatus::Planned => "planned",
        TriageStatus::Done => "done",
        TriageStatus::NotDoing => "not_doing",
    }
}

pub fn status_from_stored(stored: &str) -> TriageStatus {
    match stored {
        "looking" => TriageStatus::Looking,
        "planned" => TriageStatus::Planned,
        "done" => TriageStatus::Done,
        "not_doing" => TriageStatus::NotDoing,
        _ => TriageStatus::New,
    }
}

pub fn statuses_in(filter: StatusFilter) -> Vec<TriageStatus> {
    match filter {
        StatusFilter::Open => vec![
            TriageStatus::New,
            TriageStatus::Looking,
            TriageStatus::Planned,
        ],
        StatusFilter::Done => vec![TriageStatus::Done],
        StatusFilter::NotDoing => vec![TriageStatus::NotDoing],
        StatusFilter::Everything => vec![
            TriageStatus::New,
            TriageStatus::Looking,
            TriageStatus::Planned,
            TriageStatus::Done,
            TriageStatus::NotDoing,
        ],
    }
}

pub fn tidy_tag(tag: &str) -> String {
    tag.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn tidy_tags(tags: &[String]) -> HouseholdResult<Vec<String>> {
    let mut tidied: Vec<String> = Vec::new();
    for tag in tags.iter().map(|tag| tidy_tag(tag)) {
        if tag.chars().count() > LONGEST_TAG_CHARACTERS {
            return invalid("Keep each tag to 30 characters or fewer.");
        }
        if !tag.is_empty() && !tidied.contains(&tag) {
            tidied.push(tag);
        }
    }
    if tidied.len() > MOST_TAGS {
        return invalid("Use 10 tags at most.");
    }
    Ok(tidied)
}

pub fn tidy_search(search: Option<&str>) -> Option<String> {
    search
        .map(|words| words.trim().to_lowercase())
        .filter(|words| !words.is_empty())
        .map(|words| words.chars().take(LONGEST_SEARCH_CHARACTERS).collect())
}
