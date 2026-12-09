use chrono::Duration;
use libsql::Connection;

use super::known_networks::wrong_passwords_for;
use super::model::{
    ComingFrom, PasswordReset, SignIn, SignInOutcome, SignedInSession, StoredAccount,
};
use super::rules::{checked_password, tidy_recovery_code};
use super::sessions::end_every_session;
use super::store::{account_with_email, replace_password, replace_recovery};
use crate::attempts::limits::{RESET_BY_EMAIL_AND_NETWORK, SIGN_IN_BY_EMAIL_AND_NETWORK};
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::{fingerprint, random_recovery_code, random_token};
use crate::security_activity::model::SecurityEvent;
use crate::two_step::checking::CodeCheckOutcome;
use crate::two_step::model::{SecondStep, WaitingSignIn};
use crate::two_step::store::{finish_waiting_sign_in, save_waiting_sign_in, waiting_sign_in};

const WRONG_DETAILS: &str = "That email and password don't match. Check both and try again.";
const WRONG_RECOVERY: &str = "That email and recovery code don't match.";
const WRONG_RECOVERY_OR_CODE: &str = "That email, recovery code and two-step code don't match.";
const WRONG_CODE: &str =
    "That code didn't work. Type the newest code from your app, or a backup code you haven't used.";
const TOO_MANY_TRIES: &str = "Too many tries. Wait a little, then try again.";
const WAITING_FOR_A_CODE_LASTS: Duration = Duration::minutes(5);

impl Coordinate {
    pub async fn sign_in(
        &self,
        sign_in: SignIn,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignInOutcome> {
        let email = sign_in.email.trim().to_lowercase();
        let who = format!("{email}|{}", from.network);
        let subject = Subject {
            limit: SIGN_IN_BY_EMAIL_AND_NETWORK,
            who: &who,
        };
        let wrong_everywhere = [wrong_passwords_for(&email)];
        self.pause_new_networks_under_attack(&email, from.network, &wrong_everywhere)
            .await?;
        self.claim_attempt(&*self.database.lock().await, &subject, TOO_MANY_TRIES)
            .await?;
        let stored = account_with_email(&*self.database.lock().await, &email).await?;
        let password_hash = stored.as_ref().map(|stored| stored.password_hash.as_str());
        let matches = self
            .passwords
            .matches(&sign_in.password, password_hash)
            .await?;
        let connection = self.database.lock().await;
        if !matches {
            self.note_attempts(&connection, &wrong_everywhere).await?;
        }
        match (stored, matches) {
            (Some(stored), true) => {
                self.forget_attempts(&connection, &subject).await?;
                self.remember_sign_in_network(&connection, &email, from.network)
                    .await?;
                self.after_right_password(&connection, &stored.account.id, from.device)
                    .await
            }
            (Some(stored), false) => {
                self.note_security_event(
                    &connection,
                    &stored.account.id,
                    SecurityEvent::WrongPassword,
                    from.device,
                )
                .await?;
                Err(HouseholdError::NotSignedIn(WRONG_DETAILS.into()))
            }
            (None, _) => Err(HouseholdError::NotSignedIn(WRONG_DETAILS.into())),
        }
    }

    async fn pause_new_networks_under_attack(
        &self,
        email: &str,
        network: &str,
        wrong_everywhere: &[Subject<'_>],
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        if self.has_signed_in_from(&connection, email, network).await? {
            return Ok(());
        }
        self.ensure_not_paused(&connection, wrong_everywhere, TOO_MANY_TRIES)
            .await
    }

    pub(super) async fn after_right_password(
        &self,
        connection: &Connection,
        account_id: &str,
        device: &str,
    ) -> HouseholdResult<SignInOutcome> {
        if self.is_two_step_on(connection, account_id).await? {
            let sign_in_token = random_token();
            let waiting = WaitingSignIn {
                account_id: account_id.to_string(),
                device: device.to_string(),
            };
            let expires_at = self.clock.now() + WAITING_FOR_A_CODE_LASTS;
            save_waiting_sign_in(
                connection,
                &fingerprint(&sign_in_token),
                &waiting,
                expires_at,
            )
            .await?;
            return Ok(SignInOutcome::CodeNeeded { sign_in_token });
        }
        Ok(SignInOutcome::SignedIn(
            self.signed_in(connection, account_id, device).await?,
        ))
    }

    async fn signed_in(
        &self,
        connection: &Connection,
        account_id: &str,
        device: &str,
    ) -> HouseholdResult<SignedInSession> {
        let token = self.start_session(connection, account_id, device).await?;
        self.note_security_event(connection, account_id, SecurityEvent::SignedIn, device)
            .await?;
        Ok(SignedInSession {
            token,
            recovery_code: None,
        })
    }

    pub async fn finish_sign_in(
        &self,
        second_step: SecondStep,
    ) -> HouseholdResult<SignedInSession> {
        let refused = || HouseholdError::NotSignedIn(WRONG_CODE.into());
        let token_hash = fingerprint(&second_step.sign_in_token);
        let connection = self.database.lock().await;
        let waiting = waiting_sign_in(&connection, &token_hash, self.clock.now())
            .await?
            .ok_or_else(refused)?;
        let outcome = self
            .check_two_step_code(
                &connection,
                &waiting.account_id,
                &second_step.code,
                &waiting.device,
            )
            .await?;
        if outcome == CodeCheckOutcome::Refused
            || !finish_waiting_sign_in(&connection, &token_hash).await?
        {
            return Err(refused());
        }
        self.signed_in(&connection, &waiting.account_id, &waiting.device)
            .await
    }

    pub async fn reset_password(
        &self,
        reset: PasswordReset,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignedInSession> {
        let email = reset.email.trim().to_lowercase();
        let new_password = checked_password(&reset.new_password)?;
        let who = format!("{email}|{}", from.network);
        let subject = Subject {
            limit: RESET_BY_EMAIL_AND_NETWORK,
            who: &who,
        };
        self.claim_attempt(&*self.database.lock().await, &subject, TOO_MANY_TRIES)
            .await?;
        let stored = account_with_email(&*self.database.lock().await, &email).await?;
        let recovery_hash = stored.as_ref().map(|stored| stored.recovery_hash.as_str());
        let matches = self
            .passwords
            .matches(&tidy_recovery_code(&reset.recovery_code), recovery_hash)
            .await?;
        let Some(stored) = stored.filter(|_| matches) else {
            return Err(HouseholdError::NotSignedIn(WRONG_RECOVERY.into()));
        };
        self.require_code_if_two_step_is_on(&stored, reset.code.as_deref(), from.device)
            .await?;
        let recovery_code = random_recovery_code();
        let password_hash = self.passwords.scramble(new_password).await?;
        let recovery_hash = self.passwords.scramble(&recovery_code).await?;
        let connection = self.database.lock().await;
        replace_password(&connection, &stored.account.id, &password_hash).await?;
        replace_recovery(&connection, &stored.account.id, &recovery_hash).await?;
        end_every_session(&connection, &stored.account.id).await?;
        self.disconnect_apps_of_account(&connection, &stored.account)
            .await?;
        self.forget_attempts(&connection, &subject).await?;
        self.note_security_event(
            &connection,
            &stored.account.id,
            SecurityEvent::PasswordReset,
            from.device,
        )
        .await?;
        let token = self
            .start_session(&connection, &stored.account.id, from.device)
            .await?;
        Ok(SignedInSession {
            token,
            recovery_code: Some(recovery_code),
        })
    }

    async fn require_code_if_two_step_is_on(
        &self,
        stored: &StoredAccount,
        typed_code: Option<&str>,
        device: &str,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        if !self.is_two_step_on(&connection, &stored.account.id).await? {
            return Ok(());
        }
        let outcome = self
            .check_two_step_code(
                &connection,
                &stored.account.id,
                typed_code.unwrap_or_default(),
                device,
            )
            .await?;
        match outcome {
            CodeCheckOutcome::Accepted => Ok(()),
            CodeCheckOutcome::Refused => {
                Err(HouseholdError::NotSignedIn(WRONG_RECOVERY_OR_CODE.into()))
            }
        }
    }
}
