use libsql::Connection;

use super::authenticator::{matching_step, step_at};
use super::store::{claim_step, two_step_of, use_up_backup_code};
use crate::attempts::limits::TWO_STEP_CODES_BY_ACCOUNT;
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;
use crate::security_activity::model::SecurityEvent;

const TOO_MANY_CODES: &str = "Too many tries. Wait 15 minutes, then try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeCheckOutcome {
    Accepted,
    Refused,
}

impl Coordinate {
    pub(crate) async fn check_two_step_code(
        &self,
        connection: &Connection,
        account_id: &str,
        typed_code: &str,
        device: &str,
    ) -> HouseholdResult<CodeCheckOutcome> {
        let subject = Subject {
            limit: TWO_STEP_CODES_BY_ACCOUNT,
            who: account_id,
        };
        self.claim_attempt(connection, &subject, TOO_MANY_CODES)
            .await?;
        let event = if self
            .authenticator_code_fits(connection, account_id, typed_code)
            .await?
        {
            None
        } else if use_up_backup_code(
            connection,
            account_id,
            &self.backup_code_hash(account_id, typed_code),
        )
        .await?
        {
            Some(SecurityEvent::BackupCodeUsed)
        } else {
            self.note_security_event(
                connection,
                account_id,
                SecurityEvent::WrongTwoStepCode,
                device,
            )
            .await?;
            return Ok(CodeCheckOutcome::Refused);
        };
        if let Some(event) = event {
            self.note_security_event(connection, account_id, event, device)
                .await?;
        }
        self.forget_attempts(connection, &subject).await?;
        Ok(CodeCheckOutcome::Accepted)
    }

    async fn authenticator_code_fits(
        &self,
        connection: &Connection,
        account_id: &str,
        typed_code: &str,
    ) -> HouseholdResult<bool> {
        let Some(key) = two_step_of(connection, account_id)
            .await?
            .and_then(|stored| stored.sealed_key)
            .and_then(|sealed| self.sealer().open(&sealed))
        else {
            return Ok(false);
        };
        let now_step = step_at(self.clock.now_utc().timestamp());
        match matching_step(&key, typed_code, now_step) {
            Some(step) => claim_step(connection, account_id, step).await,
            None => Ok(false),
        }
    }
}
