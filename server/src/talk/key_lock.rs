use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;

use crate::platform::secrets::ServerSecret;

const NONCE_BYTES: usize = 12;
const KEY_PURPOSE: &[u8] = b"coordinate linked AI keys v1";

fn cipher_for(secret: &ServerSecret) -> Aes256Gcm {
    let expanded = Hkdf::<Sha256>::new(None, secret.as_bytes());
    let mut lock = [0u8; 32];
    expanded
        .expand(KEY_PURPOSE, &mut lock)
        .expect("32 bytes is a valid length");
    Aes256Gcm::new_from_slice(&lock).expect("a 32-byte key")
}

pub fn seal_key(secret: &ServerSecret, member_id: &str, key: &str) -> String {
    let mut nonce = [0u8; NONCE_BYTES];
    rand::thread_rng().fill_bytes(&mut nonce);
    let sealed = cipher_for(secret)
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: key.as_bytes(),
                aad: member_id.as_bytes(),
            },
        )
        .expect("sealing works for any key");
    format!("{}.{}", hex::encode(nonce), hex::encode(sealed))
}

pub fn open_key(secret: &ServerSecret, member_id: &str, sealed: &str) -> Option<String> {
    let (nonce_text, sealed_text) = sealed.split_once('.')?;
    let nonce = hex::decode(nonce_text).ok()?;
    if nonce.len() != NONCE_BYTES {
        return None;
    }
    let opened = cipher_for(secret)
        .decrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &hex::decode(sealed_text).ok()?,
                aad: member_id.as_bytes(),
            },
        )
        .ok()?;
    String::from_utf8(opened).ok()
}
