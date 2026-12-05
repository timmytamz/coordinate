use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

use super::secrets::ServerSecret;

const SEALING_PURPOSE: &str = "two-step-sealing";
const NONCE_LENGTH: usize = 12;

pub struct Sealer {
    key: [u8; 32],
}

impl Sealer {
    pub fn from_secret(secret: &ServerSecret) -> Sealer {
        let derived = hex::decode(secret.sign(SEALING_PURPOSE)).expect("signature is hex");
        let mut key = [0u8; 32];
        key.copy_from_slice(&derived[..32]);
        Sealer { key }
    }

    pub fn seal(&self, plain: &[u8]) -> String {
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let sealed = self
            .cipher()
            .encrypt(&nonce, plain)
            .expect("sealing a short secret works");
        hex::encode([nonce.as_slice(), &sealed].concat())
    }

    pub fn open(&self, sealed: &str) -> Option<Vec<u8>> {
        let bytes = hex::decode(sealed).ok()?;
        if bytes.len() <= NONCE_LENGTH {
            return None;
        }
        let (nonce, sealed) = bytes.split_at(NONCE_LENGTH);
        self.cipher().decrypt(Nonce::from_slice(nonce), sealed).ok()
    }

    fn cipher(&self) -> ChaCha20Poly1305 {
        ChaCha20Poly1305::new(Key::from_slice(&self.key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUTHENTICATOR_SECRET: &[u8] = b"12345678901234567890";

    fn sealer_for(text: &str) -> Sealer {
        Sealer::from_secret(&ServerSecret::from_text(text))
    }

    fn with_last_letter_changed(mut sealed: String) -> String {
        let last = sealed.pop().expect("sealed text");
        sealed.push(if last == '0' { '1' } else { '0' });
        sealed
    }

    #[test]
    fn a_sealed_secret_opens_back_to_the_same_bytes() {
        let sealer = sealer_for("the household's server secret, long enough");

        let sealed = sealer.seal(AUTHENTICATOR_SECRET);

        assert_eq!(sealer.open(&sealed), Some(AUTHENTICATOR_SECRET.to_vec()));
    }

    #[test]
    fn the_sealed_text_does_not_show_the_secret() {
        let sealed =
            sealer_for("the household's server secret, long enough").seal(AUTHENTICATOR_SECRET);

        assert!(
            !sealed.contains("1234567890") && !sealed.contains(&hex::encode(AUTHENTICATOR_SECRET))
        );
    }

    #[test]
    fn sealing_twice_gives_different_text() {
        let sealer = sealer_for("the household's server secret, long enough");

        assert_ne!(
            sealer.seal(AUTHENTICATOR_SECRET),
            sealer.seal(AUTHENTICATOR_SECRET)
        );
    }

    #[test]
    fn a_different_server_secret_cannot_open_it() {
        let sealed =
            sealer_for("the household's server secret, long enough").seal(AUTHENTICATOR_SECRET);

        assert_eq!(
            sealer_for("someone else's server secret entirely").open(&sealed),
            None
        );
    }

    #[test]
    fn tampered_or_broken_text_does_not_open() {
        let sealer = sealer_for("the household's server secret, long enough");
        let tampered = with_last_letter_changed(sealer.seal(AUTHENTICATOR_SECRET));

        assert_eq!(
            (sealer.open(&tampered), sealer.open("not sealed at all")),
            (None, None)
        );
    }
}
