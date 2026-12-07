use serde_json::json;

use super::conversation::ask_raw;
use super::link_service::require_the_person;
use super::model::SpeechDraft;
use super::providers::{can_speak, key_headers};
use super::transport::AiAsk;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::platform::errors::{AI_HAS_NO_VOICE, HouseholdError, HouseholdResult};

const OPENROUTER_SPEECH: &str = "https://openrouter.ai/api/v1/audio/speech";
const NATURAL_VOICE_MODEL: &str = "hexgrad/kokoro-82m";
const NATURAL_VOICE: &str = "af_heart";
const LONGEST_SPOKEN: usize = 4000;

impl Coordinate {
    pub async fn speak(
        &self,
        access: &HouseholdAccess,
        draft: SpeechDraft,
    ) -> HouseholdResult<Vec<u8>> {
        require_the_person(&access.actor)?;
        let text = draft.text.trim();
        if text.is_empty() || text.chars().count() > LONGEST_SPOKEN {
            return Err(HouseholdError::Invalid(
                "There's nothing short enough to read aloud.".into(),
            ));
        }
        let connection = self.ai_connection(&access.actor.member.id).await?;
        if !can_speak(connection.provider) {
            return Err(HouseholdError::AiTrouble {
                code: AI_HAS_NO_VOICE,
                message: "Your AI can't read aloud, so your device's voice is used.".into(),
            });
        }
        let body = json!({"model": NATURAL_VOICE_MODEL, "input": text, "voice": NATURAL_VOICE, "response_format": "mp3"});
        let ask = AiAsk {
            address: OPENROUTER_SPEECH.into(),
            headers: key_headers(connection.provider, &connection.key),
            body: serde_json::to_vec(&body)?,
        };
        ask_raw(&*self.ai, connection.provider, ask).await
    }
}
