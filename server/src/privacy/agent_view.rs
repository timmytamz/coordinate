use super::model::{DeviceForAgents, PrivacyForAgents};
use crate::accounts::service::SESSION_LASTS;
use crate::accounts::sessions::sessions_seen_since;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::security_activity::service::SECURITY_ACTIVITY_KEPT_FOR;
use crate::security_activity::store::activity_since;
use crate::two_step::model::TwoStepStatus;
use crate::two_step::store::{backup_codes_left, two_step_of};

const BROWSER_ONLY: &str = "Turning two-step sign-in on or off, backup codes, signing devices out and downloading data happen in the browser, by the person.";
const NO_ACCOUNT: &str = "This person has no account yet";

impl Household {
    pub async fn privacy_for_agents(&self, actor: &Actor) -> HouseholdResult<PrivacyForAgents> {
        let account_id = actor
            .member
            .account_id
            .as_deref()
            .ok_or_else(|| HouseholdError::NotFound(NO_ACCOUNT.into()))?;
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let is_on = two_step_of(&connection, account_id)
            .await?
            .is_some_and(|stored| stored.sealed_key.is_some());
        let devices = sessions_seen_since(&connection, account_id, now - SESSION_LASTS)
            .await?
            .into_iter()
            .map(|session| DeviceForAgents {
                name: session.device,
                last_used_at: session.last_seen_at,
            })
            .collect();
        Ok(PrivacyForAgents {
            two_step: TwoStepStatus {
                is_on,
                backup_codes_left: backup_codes_left(&connection, account_id).await?,
            },
            devices,
            security_activity: activity_since(
                &connection,
                account_id,
                now - SECURITY_ACTIVITY_KEPT_FOR,
            )
            .await?,
            browser_only: BROWSER_ONLY,
        })
    }
}
