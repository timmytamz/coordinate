use crate::platform::errors::{HouseholdResult, invalid};
use crate::platform::secrets::{
    CODE_GROUP_LENGTH, LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE, random_code_in_groups,
};

const JOIN_CODE_GROUPS: usize = 3;
const JOIN_CODE_LENGTH: usize = JOIN_CODE_GROUPS * CODE_GROUP_LENGTH;
const OLD_JOIN_CODE_DIGITS: usize = 8;
const OLD_CODES_STOPPED: &str =
    "Old 8-digit codes no longer work. Ask for a new join code or an invite link.";
const WHAT_A_CODE_LOOKS_LIKE: &str = "A join code is 12 letters and numbers, like ABCD-EFGH-2345";

pub fn fresh_join_code() -> String {
    random_code_in_groups(JOIN_CODE_GROUPS)
}

pub fn tidy_join_code(typed: &str) -> HouseholdResult<String> {
    let typed: String = typed
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .map(|character| character.to_ascii_uppercase())
        .collect();
    if typed.len() == OLD_JOIN_CODE_DIGITS && typed.chars().all(|digit| digit.is_ascii_digit()) {
        return invalid(OLD_CODES_STOPPED);
    }
    let is_join_code = typed.len() == JOIN_CODE_LENGTH
        && typed
            .chars()
            .all(|character| LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE.contains(character));
    if !is_join_code {
        return invalid(WHAT_A_CODE_LOOKS_LIKE);
    }
    Ok(typed)
}
