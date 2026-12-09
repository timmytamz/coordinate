use std::sync::Arc;

use hmac::{Hmac, Mac};
use rand::Rng;
use rand::distributions::Uniform;
use sha2::{Digest, Sha256};

const TOKEN_BYTES: usize = 32;
pub const LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_GROUP_LENGTH: usize = 4;
const RECOVERY_GROUPS: usize = 4;

pub fn random_token() -> String {
    let bytes: [u8; TOKEN_BYTES] = rand::thread_rng().r#gen();
    hex::encode(bytes)
}

pub fn random_recovery_code() -> String {
    random_code_in_groups(RECOVERY_GROUPS)
}

pub fn random_code_in_groups(groups: usize) -> String {
    let alphabet = LETTERS_AND_NUMBERS_THAT_NEVER_LOOK_ALIKE.as_bytes();
    let letters = Uniform::from(0..alphabet.len());
    let mut random = rand::thread_rng();
    (0..groups)
        .map(|_| {
            (0..CODE_GROUP_LENGTH)
                .map(|_| char::from(alphabet[random.sample(letters)]))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

pub fn fingerprint(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

#[derive(Clone)]
pub struct ServerSecret {
    key: Arc<Vec<u8>>,
}

impl ServerSecret {
    pub fn from_text(text: &str) -> ServerSecret {
        ServerSecret {
            key: Arc::new(text.as_bytes().to_vec()),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.key
    }

    pub fn sign(&self, text: &str) -> String {
        let mut signer = Hmac::<Sha256>::new_from_slice(&self.key).expect("any key length works");
        signer.update(text.as_bytes());
        hex::encode(signer.finalize().into_bytes())
    }

    pub fn signature_matches(&self, text: &str, signature: &str) -> bool {
        let Ok(expected) = hex::decode(signature) else {
            return false;
        };
        let mut signer = Hmac::<Sha256>::new_from_slice(&self.key).expect("any key length works");
        signer.update(text.as_bytes());
        signer.verify_slice(&expected).is_ok()
    }
}
