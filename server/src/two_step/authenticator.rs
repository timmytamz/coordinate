use hmac::{Hmac, Mac};
use sha1::Sha1;

pub const CODE_DIGITS: usize = 6;
pub const SECONDS_PER_STEP: i64 = 30;
const STEPS_OF_CLOCK_DRIFT_ALLOWED: i64 = 1;
const CODE_MODULUS: u32 = 1_000_000;

pub fn step_at(unix_seconds: i64) -> i64 {
    unix_seconds.div_euclid(SECONDS_PER_STEP)
}

pub fn code_for_step(secret: &[u8], step: i64) -> String {
    let mut signer = Hmac::<Sha1>::new_from_slice(secret).expect("any key length works");
    signer.update(&step.to_be_bytes());
    let digest = signer.finalize().into_bytes();
    let offset = usize::from(digest[digest.len() - 1] & 0x0F);
    let chunk = u32::from_be_bytes([
        digest[offset] & 0x7F,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]);
    format!("{:0width$}", chunk % CODE_MODULUS, width = CODE_DIGITS)
}

pub fn matching_step(secret: &[u8], typed_code: &str, now_step: i64) -> Option<i64> {
    let typed: String = typed_code
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    if typed.len() != CODE_DIGITS || !typed.chars().all(|letter| letter.is_ascii_digit()) {
        return None;
    }
    (now_step - STEPS_OF_CLOCK_DRIFT_ALLOWED..=now_step + STEPS_OF_CLOCK_DRIFT_ALLOWED)
        .find(|step| same_text_in_steady_time(&code_for_step(secret, *step), &typed))
}

fn same_text_in_steady_time(expected: &str, typed: &str) -> bool {
    expected.len() == typed.len()
        && expected
            .bytes()
            .zip(typed.bytes())
            .fold(0u8, |difference, (left, right)| difference | (left ^ right))
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn matches_the_published_example_codes_from_the_standard() {
        let codes: Vec<String> = [59, 1_111_111_109, 1_234_567_890, 2_000_000_000]
            .into_iter()
            .map(|seconds| code_for_step(RFC_SECRET, step_at(seconds)))
            .collect();

        assert_eq!(codes, ["287082", "081804", "005924", "279037"]);
    }

    #[test]
    fn a_new_code_starts_every_thirty_seconds() {
        assert_eq!(
            (step_at(29), step_at(30), step_at(59), step_at(60)),
            (0, 1, 1, 2)
        );
    }

    #[test]
    fn accepts_the_code_showing_now() {
        let now = step_at(1_234_567_890);

        assert_eq!(matching_step(RFC_SECRET, "005924", now), Some(now));
    }

    #[test]
    fn accepts_the_code_from_just_before_for_phones_a_little_slow() {
        let now = step_at(1_234_567_890);
        let previous_code = code_for_step(RFC_SECRET, now - 1);

        assert_eq!(
            matching_step(RFC_SECRET, &previous_code, now),
            Some(now - 1)
        );
    }

    #[test]
    fn refuses_a_code_from_two_minutes_ago() {
        let now = step_at(1_234_567_890);
        let old_code = code_for_step(RFC_SECRET, now - 4);

        assert_eq!(matching_step(RFC_SECRET, &old_code, now), None);
    }

    #[test]
    fn accepts_a_code_typed_with_a_space_in_the_middle() {
        let now = step_at(1_234_567_890);

        assert_eq!(matching_step(RFC_SECRET, "005 924", now), Some(now));
    }

    #[test]
    fn refuses_a_code_of_the_wrong_length_or_with_letters() {
        let now = step_at(1_234_567_890);

        assert_eq!(
            (
                matching_step(RFC_SECRET, "05924", now),
                matching_step(RFC_SECRET, "00592a", now)
            ),
            (None, None)
        );
    }
}
