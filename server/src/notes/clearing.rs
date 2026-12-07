use super::store::note_ids_of;
use crate::activity::model::ChangeReceipt;
use crate::activity::service::TrackedRecord;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::records::{RecordKind, load_body};

impl Household {
    pub async fn clear_agent_notes(
        &self,
        actor: &Actor,
        only_note_id: Option<&str>,
    ) -> HouseholdResult<ChangeReceipt> {
        let note_ids = match only_note_id {
            Some(note_id) => vec![self.existing_note(note_id).await?],
            None => note_ids_of(&*self.database.lock().await, &self.id).await?,
        };
        let mut change_ids = Vec::new();
        for note_id in &note_ids {
            change_ids.push(self.clear_note(actor, note_id).await?);
        }
        Ok(ChangeReceipt::of(change_ids))
    }

    async fn existing_note(&self, note_id: &str) -> HouseholdResult<String> {
        let connection = self.database.lock().await;
        load_body(&connection, &self.id, RecordKind::AgentNote, note_id)
            .await?
            .map(|_| note_id.to_string())
            .ok_or_else(|| HouseholdError::NotFound("That note".into()))
    }

    async fn clear_note(&self, actor: &Actor, note_id: &str) -> HouseholdResult<String> {
        self.delete_tracked(
            actor,
            TrackedRecord {
                record_kind: RecordKind::AgentNote,
                record_id: note_id,
                summary: "Cleared a note from an agent".into(),
            },
        )
        .await
    }
}
