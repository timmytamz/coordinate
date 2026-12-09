use chrono::Duration;

use super::model::{
    Account, AccountOverview, ComingFrom, NewAccount, NewAccountRow, PasswordChange, SignUp,
    SignedInSession,
};
use super::rules::{checked_password, tidy_email, tidy_name};
use super::sessions::{
    NewSession, end_every_session, end_other_sessions, end_session, insert_session, mark_seen,
    session_count, session_with,
};
use super::store::{account_with_email, account_with_id, insert_account, replace_password};
use crate::attempts::limits::SIGN_UP_BY_NETWORK;
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::households::store::households_for_account;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::stored_time;
use crate::platform::secrets::{fingerprint, random_recovery_code, random_token};
use crate::security_activity::model::SecurityEvent;

pub(crate) const SESSION_LASTS: Duration = Duration::days(30);
const SESSION_SEEN_EVERY: Duration = Duration::hours(1);
const TOO_MANY_SIGN_UPS: &str = "Too many new accounts from this network. Try again in an hour.";
const EMAIL_TAKEN: &str = "That email can't be used. Sign in instead, or use another.";

impl Coordinate {
    pub async fn sign_up(
        &self,
        sign_up: SignUp,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignedInSession> {
        let name = tidy_name(&sign_up.name, "Tell us your name")?;
        let email = tidy_email(&sign_up.email)?;
        let password = checked_password(&sign_up.password)?;
        let by_network = [Subject {
            limit: SIGN_UP_BY_NETWORK,
            who: from.network,
        }];
        self.ensure_not_paused(&*self.database.lock().await, &by_network, TOO_MANY_SIGN_UPS)
            .await?;
        self.note_attempts(&*self.database.lock().await, &by_network)
            .await?;
        let new_account = NewAccount {
            name: &name,
            email: &email,
            password,
        };
        self.make_account(new_account, from).await
    }

    pub(super) async fn make_account(
        &self,
        new_account: NewAccount<'_>,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignedInSession> {
        let NewAccount {
            name,
            email,
            password,
        } = new_account;
        let recovery_code = random_recovery_code();
        let password_hash = self.passwords.scramble(password).await?;
        let recovery_hash = self.passwords.scramble(&recovery_code).await?;
        let connection = self.database.lock().await;
        if account_with_email(&connection, email).await?.is_some() {
            return Err(HouseholdError::Conflict(EMAIL_TAKEN.into()));
        }
        let id = new_id();
        let row = NewAccountRow {
            id: &id,
            email,
            name,
            password_hash: &password_hash,
            recovery_hash: &recovery_hash,
            created_at: &stored_time(self.clock.now()),
        };
        insert_account(&connection, row).await?;
        self.remember_sign_in_network(&connection, email, from.network)
            .await?;
        let token = self.start_session(&connection, &id, from.device).await?;
        self.note_security_event(&connection, &id, SecurityEvent::SignedUp, from.device)
            .await?;
        Ok(SignedInSession {
            token,
            recovery_code: Some(recovery_code),
        })
    }

    pub async fn account_for_session(&self, token: &str) -> HouseholdResult<Account> {
        let token_hash = fingerprint(token);
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let session = session_with(&connection, &token_hash)
            .await?
            .filter(|session| session.last_seen_at + SESSION_LASTS > now)
            .ok_or(HouseholdError::Unauthorised)?;
        if session.last_seen_at + SESSION_SEEN_EVERY < now {
            mark_seen(&connection, &token_hash, now).await?;
        }
        Ok(session.account)
    }

    pub async fn sign_out(&self, token: &str) -> HouseholdResult<()> {
        end_session(&*self.database.lock().await, &fingerprint(token)).await
    }

    pub async fn sign_out_everywhere(
        &self,
        account: &Account,
        device: &str,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        end_every_session(&connection, &account.id).await?;
        self.disconnect_apps_of_account(&connection, account)
            .await?;
        self.note_security_event(
            &connection,
            &account.id,
            SecurityEvent::SignedOutEverywhere,
            device,
        )
        .await
    }

    pub async fn change_password(
        &self,
        account: &Account,
        this_session: &str,
        change: PasswordChange,
        device: &str,
    ) -> HouseholdResult<()> {
        let new_password = checked_password(&change.new_password)?;
        self.confirm_password(account, &change.current_password)
            .await?;
        let password_hash = self.passwords.scramble(new_password).await?;
        let connection = self.database.lock().await;
        replace_password(&connection, &account.id, &password_hash).await?;
        self.disconnect_apps_of_account(&connection, account)
            .await?;
        end_other_sessions(&connection, &account.id, &fingerprint(this_session)).await?;
        self.note_security_event(
            &connection,
            &account.id,
            SecurityEvent::PasswordChanged,
            device,
        )
        .await
    }

    pub async fn overview(&self, account: &Account) -> HouseholdResult<AccountOverview> {
        let connection = self.database.lock().await;
        Ok(AccountOverview {
            name: account.name.clone(),
            email: account.email.clone(),
            households: households_for_account(&connection, &account.id).await?,
            signed_in_devices: session_count(&connection, &account.id).await?,
        })
    }

    pub async fn confirm_password(&self, account: &Account, password: &str) -> HouseholdResult<()> {
        let stored = account_with_id(&*self.database.lock().await, &account.id).await?;
        let password_hash = stored.as_ref().map(|stored| stored.password_hash.as_str());
        if self.passwords.matches(password, password_hash).await? {
            Ok(())
        } else {
            Err(HouseholdError::Forbidden(
                "That password isn't right.".into(),
            ))
        }
    }

    pub(crate) async fn start_session(
        &self,
        connection: &libsql::Connection,
        account_id: &str,
        device: &str,
    ) -> HouseholdResult<String> {
        let token = random_token();
        let session = NewSession {
            token_hash: &fingerprint(&token),
            account_id,
            device,
        };
        insert_session(connection, session, self.clock.now()).await?;
        Ok(token)
    }
}
