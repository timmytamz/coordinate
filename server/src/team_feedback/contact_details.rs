const FEWEST_DIGITS_IN_A_PHONE_NUMBER: usize = 8;
const STREET_WORDS: [&str; 10] = [
    "street", "st", "road", "rd", "avenue", "ave", "drive", "dr", "lane", "court",
];

fn looks_like_an_email(word: &str) -> bool {
    word.split_once('@')
        .is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.'))
}

fn is_house_number(word: &str) -> bool {
    word.chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit())
}

fn looks_like_a_street_address(words: &[String]) -> bool {
    words.windows(3).any(|trio| {
        is_house_number(&trio[0])
            && trio[1].chars().all(|character| character.is_alphabetic())
            && STREET_WORDS.contains(&trio[2].as_str())
    })
}

pub fn may_contain_contact_details(message: &str) -> bool {
    let digits = message
        .chars()
        .filter(|character| character.is_ascii_digit())
        .count();
    let words: Vec<String> = message
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|character: char| !character.is_alphanumeric() && character != '@')
                .to_lowercase()
        })
        .collect();
    digits >= FEWEST_DIGITS_IN_A_PHONE_NUMBER
        || words.iter().any(|word| looks_like_an_email(word))
        || looks_like_a_street_address(&words)
}

#[cfg(test)]
mod tests {
    use super::may_contain_contact_details;

    #[test]
    fn a_phone_number_with_spaces_is_spotted() {
        assert!(may_contain_contact_details(
            "Call me on 0412 345 678 about it"
        ));
    }

    #[test]
    fn an_email_address_is_spotted() {
        assert!(may_contain_contact_details(
            "Write to sam.lee@example.com, thanks!"
        ));
    }

    #[test]
    fn a_street_address_is_spotted() {
        assert!(may_contain_contact_details(
            "We live at 12 Smith St in Newtown"
        ));
    }

    #[test]
    fn an_everyday_idea_with_a_small_number_is_not_flagged() {
        assert!(!may_contain_contact_details(
            "Let me set 3 reminders for the bins on the street"
        ));
    }

    #[test]
    fn an_at_sign_without_an_address_is_not_flagged() {
        assert!(!may_contain_contact_details(
            "Ping @Alex when the milk runs out"
        ));
    }
}
