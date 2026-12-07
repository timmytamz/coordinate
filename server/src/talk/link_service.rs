use super::conversation::check_link;
use super::key_lock::{open_key, seal_key};
use super::link_store::{StoredLink, forget_link, link_of, save_link};
use super::model::{AiConnection, AiLinkDraft, AiLinkStatus, AiProvider, LinkedAi};
use super::providers::{ai_name, can_speak, default_model, needs_a_key, wire_for};
use super::wire::{person_message, request_body};
use crate::coordinate::Coordinate;
use crate::households::model::Hosting;
use crate::members::access::HouseholdAccess;
use crate::members::model::{Access, Actor};
use crate::platform::errors::{HouseholdError, HouseholdResult, LINK_YOUR_AI};

const LONGEST_KEY: usize = 500;
const LONGEST_MODEL: usize = 120;
const LINK_CHECK_SYSTEM: &str = "Reply with one word.";
const LINK_CHECK_MESSAGE: &str = "Say hello.";

pub fn require_the_person(actor: &Actor) -> HouseholdResult<()> {
    if actor.access == Access::Agent {
        return Err(HouseholdError::Forbidden(
            "Only the person themselves can do this, in Coordinate.".into(),
        ));
    }
    Ok(())
}

fn cleaned_key(draft: &AiLinkDraft) -> HouseholdResult<String> {
    cleaned_pasted_key(draft.key.as_deref(), needs_a_key(draft.provider))
}

pub fn cleaned_pasted_key(pasted: Option<&str>, is_needed: bool) -> HouseholdResult<String> {
    let key = pasted.unwrap_or_default().trim().to_string();
    if is_needed && key.is_empty() {
        return Err(HouseholdError::Invalid("Paste your key first.".into()));
    }
    if key.len() > LONGEST_KEY || key.chars().any(char::is_whitespace) {
        return Err(HouseholdError::Invalid(
            "That doesn't look like a key.".into(),
        ));
    }
    Ok(key)
}

fn cleaned_model(draft: &AiLinkDraft) -> HouseholdResult<String> {
    let model = draft
        .model
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .unwrap_or(default_model(draft.provider));
    if model.len() > LONGEST_MODEL {
        return Err(HouseholdError::Invalid(
            "That model name is too long.".into(),
        ));
    }
    Ok(model.to_string())
}

fn home_address(draft: &AiLinkDraft, hosting: Hosting) -> HouseholdResult<Option<String>> {
    if draft.provider != AiProvider::Ollama {
        return Ok(None);
    }
    if hosting == Hosting::Cloud {
        return Err(HouseholdError::Invalid(
            "A home-computer AI only works when Coordinate runs at home.".into(),
        ));
    }
    let address = draft.address.as_deref().unwrap_or_default().trim();
    if !(address.starts_with("http://") || address.starts_with("https://")) {
        return Err(HouseholdError::Invalid(
            "Type the address, like http://192.168.1.20:11434".into(),
        ));
    }
    Ok(Some(address.to_string()))
}

fn linked_from(link: &StoredLink) -> LinkedAi {
    LinkedAi {
        provider: link.provider,
        name: ai_name(link.provider, &link.model),
        model: link.model.clone(),
        can_speak: can_speak(link.provider),
        linked_at: link.linked_at,
    }
}

impl Coordinate {
    pub async fn ai_link_status(&self, access: &HouseholdAccess) -> HouseholdResult<AiLinkStatus> {
        let link = link_of(&*self.database.lock().await, &access.actor.member.id).await?;
        Ok(AiLinkStatus {
            linked: link.as_ref().map(linked_from),
            home_ai_allowed: self.hosting() == Hosting::Home,
        })
    }

    pub async fn link_ai(
        &self,
        access: &HouseholdAccess,
        draft: AiLinkDraft,
    ) -> HouseholdResult<AiLinkStatus> {
        require_the_person(&access.actor)?;
        let connection = AiConnection {
            provider: draft.provider,
            key: cleaned_key(&draft)?,
            model: cleaned_model(&draft)?,
            address: home_address(&draft, self.hosting())?,
        };
        self.check_and_save(access, connection).await
    }

    pub(crate) async fn check_and_save(
        &self,
        access: &HouseholdAccess,
        connection: AiConnection,
    ) -> HouseholdResult<AiLinkStatus> {
        self.check_ai_answers(&connection).await?;
        let member_id = &access.actor.member.id;
        let link = StoredLink {
            provider: connection.provider,
            model: connection.model,
            sealed_key: seal_key(&self.secret, member_id, &connection.key),
            address: connection.address,
            linked_at: self.clock.now(),
        };
        save_link(&*self.database.lock().await, member_id, &link).await?;
        self.ai_link_status(access).await
    }

    pub(crate) async fn check_ai_answers(&self, connection: &AiConnection) -> HouseholdResult<()> {
        let body = request_body(
            wire_for(connection.provider),
            &connection.model,
            LINK_CHECK_SYSTEM,
            &[],
            &[person_message(LINK_CHECK_MESSAGE)],
        );
        check_link(&*self.ai, connection, &body).await
    }

    pub async fn unlink_ai(&self, access: &HouseholdAccess) -> HouseholdResult<()> {
        require_the_person(&access.actor)?;
        forget_link(&*self.database.lock().await, &access.actor.member.id).await
    }

    pub(crate) async fn ai_connection(&self, member_id: &str) -> HouseholdResult<AiConnection> {
        let link = link_of(&*self.database.lock().await, member_id)
            .await?
            .ok_or_else(|| HouseholdError::AiTrouble {
                code: LINK_YOUR_AI,
                message: "Link your AI first.".into(),
            })?;
        let key = open_key(&self.secret, member_id, &link.sealed_key).ok_or_else(|| {
            HouseholdError::AiTrouble {
                code: LINK_YOUR_AI,
                message: "Your AI's key can't be read any more. Link it again.".into(),
            }
        })?;
        Ok(AiConnection {
            provider: link.provider,
            model: link.model,
            key,
            address: link.address,
        })
    }
}
