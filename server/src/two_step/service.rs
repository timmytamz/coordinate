use libsql::Connection;
use rand::Rng;

use super::authenticator::{matching_step, step_at};
use super::backup_codes::{new_backup_codes, tidy_backup_code};
use super::base32::base32_without_padding;
use super::checking::CodeCheckOutcome;
use super::model::{
    AuthenticatorSetUp, BackupCodes, PasswordAndCode, PasswordCheck, TwoStepStatus,
};
use super::picture::square_picture_of;
use super::store::{
    backup_codes_left, forget_two_step_of, replace_backup_codes, save_waiting_key,
    switch_on_waiting_key, two_step_of,
};
use crate::accounts::device_names::UNKNOWN_DEVICE;
use crate::accounts::model::Account;
use crate::accounts::sessions::end_other_sessions;
use crate::accounts::store::account_with_email;
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::sealing::Sealer;
use crate::platform::secrets::fingerprint;
use crate::security_activity::model::SecurityEvent;

const AUTHENTICATOR_KEY_BYTES: usize = 20;
const ISSUER: &str = "Coordinate";
const ALREADY_ON: &str =
    "Two-step sign-in is already on. Turn it off first to move it to a new app.";
const NOT_STARTED: &str = "Start again: scan the picture, then type the code.";
const WRONG_CODE: &str = "That code didn't match. Check the time on your phone is set automatically, then type the newest code.";
const COMMAND_LINE: &str = "Coordinate's command line";
const NOT_ON: &str = "Two-step sign-in is off.";

fn label_for(email: &str) -> String {
    email
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

impl Coordinate {
    pub(crate) fn sealer(&self) -> Sealer {
        Sealer::from_secret(&self.secret)
    }

    pub(crate) fn backup_code_hash(&self, account_id: &str, code: &str) -> String {
        self.secret.sign(&format!(
            "backup-code|{account_id}|{}",
            tidy_backup_code(code)
        ))
    }

    pub(crate) async fn is_two_step_on(
        &self,
        connection: &Connection,
        account_id: &str,
    ) -> HouseholdResult<bool> {
        Ok(two_step_of(connection, account_id)
            .await?
            .is_some_and(|stored| stored.sealed_key.is_some()))
    }

    pub async fn two_step_status(&self, account: &Account) -> HouseholdResult<TwoStepStatus> {
        let connection = self.database.lock().await;
        Ok(TwoStepStatus {
            is_on: self.is_two_step_on(&connection, &account.id).await?,
            backup_codes_left: backup_codes_left(&connection, &account.id).await?,
        })
    }

    pub async fn start_two_step(
        &self,
        account: &Account,
        check: PasswordCheck,
    ) -> HouseholdResult<AuthenticatorSetUp> {
        self.confirm_password(account, &check.password).await?;
        let connection = self.database.lock().await;
        if self.is_two_step_on(&connection, &account.id).await? {
            return Err(HouseholdError::Conflict(ALREADY_ON.into()));
        }
        let key_bytes: [u8; AUTHENTICATOR_KEY_BYTES] = rand::thread_rng().r#gen();
        save_waiting_key(&connection, &account.id, &self.sealer().seal(&key_bytes)).await?;
        let key = base32_without_padding(&key_bytes);
        let address = format!(
            "otpauth://totp/{ISSUER}:{}?secret={key}&issuer={ISSUER}",
            label_for(&account.email)
        );
        Ok(AuthenticatorSetUp {
            picture: square_picture_of(&address),
            key,
            address,
        })
    }

    pub async fn confirm_two_step(
        &self,
        account: &Account,
        this_session: &str,
        typed_code: &str,
        device: &str,
    ) -> HouseholdResult<BackupCodes> {
        let connection = self.database.lock().await;
        let waiting_key = two_step_of(&connection, &account.id)
            .await?
            .filter(|stored| stored.sealed_key.is_none())
            .and_then(|stored| stored.waiting_key)
            .and_then(|sealed| self.sealer().open(&sealed))
            .ok_or_else(|| HouseholdError::Conflict(NOT_STARTED.into()))?;
        let now_step = step_at(self.clock.now_utc().timestamp());
        let step = matching_step(&waiting_key, typed_code, now_step)
            .ok_or_else(|| HouseholdError::Forbidden(WRONG_CODE.into()))?;
        if !switch_on_waiting_key(&connection, &account.id, step).await? {
            return Err(HouseholdError::Conflict(NOT_STARTED.into()));
        }
        let backup_codes = self
            .store_new_backup_codes(&connection, &account.id)
            .await?;
        end_other_sessions(&connection, &account.id, &fingerprint(this_session)).await?;
        self.note_security_event(&connection, &account.id, SecurityEvent::TwoStepOn, device)
            .await?;
        Ok(backup_codes)
    }

    pub async fn turn_off_two_step(
        &self,
        account: &Account,
        check: PasswordAndCode,
        device: &str,
    ) -> HouseholdResult<()> {
        self.confirm_password_and_code(account, &check, device)
            .await?;
        let connection = self.database.lock().await;
        forget_two_step_of(&connection, &account.id).await?;
        self.note_security_event(&connection, &account.id, SecurityEvent::TwoStepOff, device)
            .await
    }

    pub async fn renew_backup_codes(
        &self,
        account: &Account,
        check: PasswordAndCode,
        device: &str,
    ) -> HouseholdResult<BackupCodes> {
        self.confirm_password_and_code(account, &check, device)
            .await?;
        let connection = self.database.lock().await;
        let backup_codes = self
            .store_new_backup_codes(&connection, &account.id)
            .await?;
        self.note_security_event(
            &connection,
            &account.id,
            SecurityEvent::BackupCodesRenewed,
            device,
        )
        .await?;
        Ok(backup_codes)
    }

    pub async fn turn_off_two_step_for_email(&self, email: &str) -> HouseholdResult<bool> {
        let connection = self.database.lock().await;
        let Some(stored) = account_with_email(&connection, &email.trim().to_lowercase()).await?
        else {
            return Ok(false);
        };
        forget_two_step_of(&connection, &stored.account.id).await?;
        self.note_security_event(
            &connection,
            &stored.account.id,
            SecurityEvent::TwoStepOff,
            COMMAND_LINE,
        )
        .await?;
        Ok(true)
    }

    pub(crate) async fn confirm_code_if_two_step_is_on(
        &self,
        account: &Account,
        typed_code: Option<&str>,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        if !self.is_two_step_on(&connection, &account.id).await? {
            return Ok(());
        }
        self.require_right_code(
            &connection,
            &account.id,
            typed_code.unwrap_or_default(),
            UNKNOWN_DEVICE,
        )
        .await
    }

    async fn require_right_code(
        &self,
        connection: &Connection,
        account_id: &str,
        typed_code: &str,
        device: &str,
    ) -> HouseholdResult<()> {
        match self
            .check_two_step_code(connection, account_id, typed_code, device)
            .await?
        {
            CodeCheckOutcome::Accepted => Ok(()),
            CodeCheckOutcome::Refused => Err(HouseholdError::Forbidden(WRONG_CODE.into())),
        }
    }

    async fn confirm_password_and_code(
        &self,
        account: &Account,
        check: &PasswordAndCode,
        device: &str,
    ) -> HouseholdResult<()> {
        self.confirm_password(account, &check.password).await?;
        let connection = self.database.lock().await;
        if !self.is_two_step_on(&connection, &account.id).await? {
            return Err(HouseholdError::Conflict(NOT_ON.into()));
        }
        self.require_right_code(&connection, &account.id, &check.code, device)
            .await
    }

    async fn store_new_backup_codes(
        &self,
        connection: &Connection,
        account_id: &str,
    ) -> HouseholdResult<BackupCodes> {
        let backup_codes = new_backup_codes();
        let hashes: Vec<String> = backup_codes
            .iter()
            .map(|code| self.backup_code_hash(account_id, code))
            .collect();
        replace_backup_codes(connection, account_id, &hashes).await?;
        Ok(BackupCodes { backup_codes })
    }
}
