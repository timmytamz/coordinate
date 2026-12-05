use rand::Rng;
use rand::distributions::Uniform;

pub const BACKUP_CODE_COUNT: usize = 10;
const BACKUP_ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
const HALF_LENGTH: usize = 5;

pub fn new_backup_codes() -> Vec<String> {
    let letters = Uniform::from(0..BACKUP_ALPHABET.len());
    let mut random = rand::thread_rng();
    let mut half = || -> String {
        (0..HALF_LENGTH)
            .map(|_| char::from(BACKUP_ALPHABET[random.sample(letters)]))
            .collect()
    };
    (0..BACKUP_CODE_COUNT)
        .map(|_| format!("{}-{}", half(), half()))
        .collect()
}

pub fn tidy_backup_code(typed: &str) -> String {
    typed
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric())
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_ten_codes_of_two_five_letter_halves() {
        let codes = new_backup_codes();

        assert!(
            codes.len() == 10
                && codes
                    .iter()
                    .all(|code| code.len() == 11 && code.as_bytes()[5] == b'-')
        );
    }

    #[test]
    fn a_code_typed_in_capitals_or_with_spaces_counts_the_same() {
        assert_eq!(
            tidy_backup_code(" 4KD9C 27MXA "),
            tidy_backup_code("4kd9c-27mxa")
        );
    }
}
