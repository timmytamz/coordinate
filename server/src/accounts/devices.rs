use super::model::{Account, SignedInDevice};
use super::service::SESSION_LASTS;
use super::sessions::{end_other_sessions, end_session, sessions_seen_since};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::fingerprint;
use crate::security_activity::model::SecurityEvent;

const DEVICE_ID_LENGTH: usize = 24;

impl Coordinate {
    fn device_id(&self, token_hash: &str) -> String {
        self.secret.sign(&format!("device|{token_hash}"))[..DEVICE_ID_LENGTH].to_string()
    }

    pub async fn signed_in_devices(
        &self,
        account: &Account,
        this_session: &str,
    ) -> HouseholdResult<Vec<SignedInDevice>> {
        let this_hash = fingerprint(this_session);
        let cut_off = self.clock.now() - SESSION_LASTS;
        let sessions =
            sessions_seen_since(&*self.database.lock().await, &account.id, cut_off).await?;
        Ok(sessions
            .into_iter()
            .map(|session| SignedInDevice {
                id: self.device_id(&session.token_hash),
                is_this_device: session.token_hash == this_hash,
                name: session.device,
                last_used_at: session.last_seen_at,
            })
            .collect())
    }

    pub async fn sign_out_device(
        &self,
        account: &Account,
        device_id: &str,
        device: &str,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let cut_off = self.clock.now() - SESSION_LASTS;
        let session = sessions_seen_since(&connection, &account.id, cut_off)
            .await?
            .into_iter()
            .find(|session| self.device_id(&session.token_hash) == device_id)
            .ok_or_else(|| HouseholdError::NotFound("That device".into()))?;
        end_session(&connection, &session.token_hash).await?;
        self.note_security_event(
            &connection,
            &account.id,
            SecurityEvent::DeviceSignedOut,
            device,
        )
        .await
    }

    pub async fn sign_out_other_devices(
        &self,
        account: &Account,
        this_session: &str,
        device: &str,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        end_other_sessions(&connection, &account.id, &fingerprint(this_session)).await?;
        self.note_security_event(
            &connection,
            &account.id,
            SecurityEvent::SignedOutOtherDevices,
            device,
        )
        .await
    }
}
