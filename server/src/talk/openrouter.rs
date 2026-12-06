use base64ct::{Base64UrlUnpadded, Encoding};
use chrono::Duration;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::conversation::ask_raw;
use super::link_service::require_the_person;
use super::link_store::{save_sign_in, take_sign_in};
use super::model::{AiConnection, AiLinkStatus, AiProvider, OpenRouterStart};
use super::providers::{default_model, key_headers};
use super::transport::AiAsk;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::random_token;

const OPENROUTER_SIGN_IN: &str = "https://openrouter.ai/auth";
const OPENROUTER_KEY_EXCHANGE: &str = "https://openrouter.ai/api/v1/auth/keys";
const TALK_PAGE: &str = "/talk";
const MINUTES_TO_FINISH_SIGNING_IN: i64 = 10;
const CHALLENGE_METHOD: &str = "S256";

pub fn challenge_for(verifier: &str) -> String {
    Base64UrlUnpadded::encode_string(&Sha256::digest(verifier.as_bytes()))
}

fn sign_in_address(origin: &str, verifier: &str) -> String {
    let callback = format!("{origin}{TALK_PAGE}");
    let challenge = challenge_for(verifier);
    reqwest::Url::parse_with_params(
        OPENROUTER_SIGN_IN,
        [
            ("callback_url", callback.as_str()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", CHALLENGE_METHOD),
        ],
    )
    .expect("the OpenRouter address is valid")
    .to_string()
}

fn start_again() -> HouseholdError {
    HouseholdError::Invalid("Start signing in with OpenRouter again.".into())
}

impl Coordinate {
    pub async fn start_openrouter_sign_in(
        &self,
        access: &HouseholdAccess,
        origin: &str,
    ) -> HouseholdResult<OpenRouterStart> {
        require_the_person(&access.actor)?;
        let verifier = random_token();
        save_sign_in(
            &*self.database.lock().await,
            &access.actor.member.id,
            &verifier,
            self.clock.now(),
        )
        .await?;
        Ok(OpenRouterStart {
            address: sign_in_address(origin, &verifier),
        })
    }

    pub async fn finish_openrouter_sign_in(
        &self,
        access: &HouseholdAccess,
        code: &str,
    ) -> HouseholdResult<AiLinkStatus> {
        require_the_person(&access.actor)?;
        let started_after = self.clock.now() - Duration::minutes(MINUTES_TO_FINISH_SIGNING_IN);
        let verifier = take_sign_in(
            &*self.database.lock().await,
            &access.actor.member.id,
            started_after,
        )
        .await?
        .ok_or_else(start_again)?;
        let body = json!({"code": code, "code_verifier": verifier, "code_challenge_method": CHALLENGE_METHOD});
        let ask = AiAsk {
            address: OPENROUTER_KEY_EXCHANGE.into(),
            headers: key_headers(AiProvider::Ollama, ""),
            body: serde_json::to_vec(&body)?,
        };
        let answer: Value =
            serde_json::from_slice(&ask_raw(&*self.ai, AiProvider::Openrouter, ask).await?)
                .map_err(|_| start_again())?;
        let key = answer["key"].as_str().ok_or_else(start_again)?.to_string();
        let connection = AiConnection {
            provider: AiProvider::Openrouter,
            model: default_model(AiProvider::Openrouter).to_string(),
            key,
            address: None,
        };
        self.check_and_save(access, connection).await
    }
}
