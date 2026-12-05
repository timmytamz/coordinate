const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const BITS_PER_LETTER: u32 = 5;
const BITS_PER_BYTE: u32 = 8;
const LETTER_MASK: u32 = 0b1_1111;

pub fn base32_without_padding(bytes: &[u8]) -> String {
    let mut letters = String::new();
    let mut buffer: u32 = 0;
    let mut bits_waiting: u32 = 0;
    for byte in bytes {
        buffer = (buffer << BITS_PER_BYTE) | u32::from(*byte);
        bits_waiting += BITS_PER_BYTE;
        while bits_waiting >= BITS_PER_LETTER {
            bits_waiting -= BITS_PER_LETTER;
            letters.push(letter_for((buffer >> bits_waiting) & LETTER_MASK));
        }
    }
    if bits_waiting > 0 {
        letters.push(letter_for(
            (buffer << (BITS_PER_LETTER - bits_waiting)) & LETTER_MASK,
        ));
    }
    letters
}

pub fn bytes_from_base32(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits_waiting: u32 = 0;
    for letter in text.chars().filter(|letter| !letter.is_whitespace()) {
        let value = ALPHABET
            .iter()
            .position(|known| char::from(*known) == letter.to_ascii_uppercase())?;
        buffer = ((buffer << BITS_PER_LETTER) | value as u32) & 0xFFFF;
        bits_waiting += BITS_PER_LETTER;
        if bits_waiting >= BITS_PER_BYTE {
            bits_waiting -= BITS_PER_BYTE;
            bytes.push(((buffer >> bits_waiting) & 0xFF) as u8);
        }
    }
    Some(bytes)
}

fn letter_for(value: u32) -> char {
    char::from(ALPHABET[value as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_standard_example_word_in_base32() {
        assert_eq!(base32_without_padding(b"foobar"), "MZXW6YTBOI");
    }

    #[test]
    fn writes_a_twenty_byte_authenticator_secret_as_32_letters() {
        assert_eq!(base32_without_padding(&[0u8; 20]).len(), 32);
    }

    #[test]
    fn reads_base32_back_ignoring_spaces_and_lower_case() {
        assert_eq!(bytes_from_base32("mzxw 6ytb oi"), Some(b"foobar".to_vec()));
    }

    #[test]
    fn refuses_letters_that_are_not_base32() {
        assert_eq!(bytes_from_base32("MZXW1"), None);
    }
}
