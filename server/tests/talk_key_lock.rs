use coordinate::platform::secrets::ServerSecret;
use coordinate::talk::key_lock::{open_key, seal_key};

const OUR_SECRET: &str = "a-long-server-secret-for-tests-0123456789";
const KEY: &str = "sk-ant-api03-alex-test-key-0001";

#[test]
fn a_sealed_key_does_not_contain_the_key() {
    let secret = ServerSecret::from_text(OUR_SECRET);

    let sealed = seal_key(&secret, "member-alex", KEY);

    assert!(!sealed.contains(KEY));
}

#[test]
fn a_sealed_key_opens_back_to_the_same_key() {
    let secret = ServerSecret::from_text(OUR_SECRET);
    let sealed = seal_key(&secret, "member-alex", KEY);

    let opened = open_key(&secret, "member-alex", &sealed);

    assert_eq!(opened.as_deref(), Some(KEY));
}

#[test]
fn sealing_the_same_key_twice_looks_different() {
    let secret = ServerSecret::from_text(OUR_SECRET);

    let first = seal_key(&secret, "member-alex", KEY);
    let second = seal_key(&secret, "member-alex", KEY);

    assert_ne!(first, second);
}

#[test]
fn a_key_sealed_for_one_person_cannot_be_opened_as_another() {
    let secret = ServerSecret::from_text(OUR_SECRET);
    let sealed = seal_key(&secret, "member-alex", KEY);

    let opened = open_key(&secret, "member-sam", &sealed);

    assert_eq!(opened, None);
}

#[test]
fn a_key_cannot_be_opened_with_another_copys_secret() {
    let sealed = seal_key(&ServerSecret::from_text(OUR_SECRET), "member-alex", KEY);

    let opened = open_key(
        &ServerSecret::from_text("another-copys-secret-9876543210-abcdef"),
        "member-alex",
        &sealed,
    );

    assert_eq!(opened, None);
}

#[test]
fn a_damaged_sealed_key_opens_to_nothing() {
    let secret = ServerSecret::from_text(OUR_SECRET);

    let opened = open_key(&secret, "member-alex", "not-a-sealed-key");

    assert_eq!(opened, None);
}
