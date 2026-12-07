const SECRET_PREFIXES: [&str; 14] = [
    "sk-",
    "sk_live_",
    "sk_test_",
    "ghp_",
    "gho_",
    "ghs_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xai-",
    "pul-",
    "AKIA",
    "AIza",
];
const SHORTEST_SECRET_AFTER_PREFIX: usize = 16;
const SHORTEST_RANDOM_LOOKING_SECRET: usize = 32;
const SHORTEST_HEX_SECRET: usize = 48;
const PRIVATE_KEY_HEADER: &str = "-----BEGIN";
const SECRET_LABELS: [&str; 5] = ["password", "passwd", "secret", "token", "api_key"];

pub fn looks_like_a_secret(text: &str) -> bool {
    text.contains(PRIVATE_KEY_HEADER)
        || words(text).any(is_secret_shaped)
        || has_labelled_secret(text)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| {
        character.is_whitespace() || matches!(character, '"' | '\'' | '`' | ',' | ';' | '(' | ')')
    })
    .filter(|word| !word.is_empty())
}

fn is_secret_shaped(word: &str) -> bool {
    has_secret_prefix(word) || is_random_looking(word) || is_long_hex(word)
}

fn has_secret_prefix(word: &str) -> bool {
    SECRET_PREFIXES.iter().any(|prefix| {
        word.strip_prefix(prefix).is_some_and(|rest| {
            rest.len() >= SHORTEST_SECRET_AFTER_PREFIX && rest.chars().all(is_token_character)
        })
    })
}

fn is_random_looking(word: &str) -> bool {
    word.len() >= SHORTEST_RANDOM_LOOKING_SECRET
        && word.chars().all(is_token_character)
        && word.chars().any(|character| character.is_ascii_uppercase())
        && word.chars().any(|character| character.is_ascii_lowercase())
        && word.chars().any(|character| character.is_ascii_digit())
}

fn is_long_hex(word: &str) -> bool {
    word.len() >= SHORTEST_HEX_SECRET && word.chars().all(|character| character.is_ascii_hexdigit())
}

fn is_token_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '+' | '/' | '=')
}

fn has_labelled_secret(text: &str) -> bool {
    let lowered = text.to_lowercase();
    SECRET_LABELS.iter().any(|label| {
        lowered.match_indices(label).any(|(start, _)| {
            let after = lowered[start + label.len()..].trim_start();
            let value = after
                .strip_prefix('=')
                .or_else(|| after.strip_prefix(':'))
                .map(str::trim_start);
            value.is_some_and(|value| {
                value.split_whitespace().next().is_some_and(|first| {
                    first.len() >= 6 && !first.contains('/') && !first.contains('\\')
                })
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::looks_like_a_secret;

    #[test]
    fn a_github_token_looks_like_a_secret() {
        assert!(looks_like_a_secret(
            "token ghp_9fQ2xLm4Rt7Vb1Nc8Kd3Hs6Pw0Zy5Ua2Je4G"
        ));
    }

    #[test]
    fn an_anthropic_or_openai_key_looks_like_a_secret() {
        assert!(looks_like_a_secret(
            "use sk-ant-api03-AbCdEfGhIjKlMnOpQrStUv"
        ));
    }

    #[test]
    fn a_pulumi_access_token_looks_like_a_secret() {
        assert!(looks_like_a_secret(concat!(
            "PULUMI_ACCESS_TOKEN pul",
            "-0123456789abcdef0123456789abcdef01234567"
        )));
    }

    #[test]
    fn an_aws_access_key_looks_like_a_secret() {
        assert!(looks_like_a_secret("AKIAIOSFODNN7EXAMPLEXY"));
    }

    #[test]
    fn a_private_key_looks_like_a_secret() {
        assert!(looks_like_a_secret("-----BEGIN OPENSSH PRIVATE KEY-----"));
    }

    #[test]
    fn a_coordinate_agent_key_looks_like_a_secret() {
        assert!(looks_like_a_secret(
            "key 3f9a0c7e1b2d4f6a8c0e2b4d6f8a0c2e4b6d8f0a2c4e6b8d0f2a4c6e8b0d2f4a"
        ));
    }

    #[test]
    fn a_password_written_after_a_label_looks_like_a_secret() {
        assert!(looks_like_a_secret("The password: Hunter2Spring!"));
    }

    #[test]
    fn a_long_random_mix_of_letters_and_digits_looks_like_a_secret() {
        assert!(looks_like_a_secret(
            "value Xk29fLq8Zr7Tm3Vb5Nc1Hd6Pw4Ja0YsQe"
        ));
    }

    #[test]
    fn a_git_commit_id_is_fine() {
        assert!(!looks_like_a_secret(
            "Merged as 80db1c8a4e2f9b7c6d5e4f3a2b1c0d9e8f7a6b5c"
        ));
    }

    #[test]
    fn naming_where_a_secret_lives_is_fine() {
        assert!(!looks_like_a_secret(
            "Use TURSO_AUTH_TOKEN from C:\\Users\\Arceu\\wander-secrets.env, don't print it"
        ));
    }

    #[test]
    fn a_password_label_pointing_at_a_file_is_fine() {
        assert!(!looks_like_a_secret("password: see C:\\secrets\\vault.env"));
    }

    #[test]
    fn an_ordinary_task_is_fine() {
        assert!(!looks_like_a_secret(
            "Run pulumi up for the staging stack and report how many resources changed"
        ));
    }

    #[test]
    fn a_web_address_is_fine() {
        assert!(!looks_like_a_secret(
            "See https://github.com/timmytamz/coordinate/pull/51 for the change"
        ));
    }
}
