use super::model::{Account, ComingFrom, NewAccount, SignInOutcome, SignedInSession};
use super::rules::{tidy_email, tidy_name};
use super::store::{account_with_email, account_with_id};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::random_token;

const NO_SUCH_ACCOUNT: &str = "That account isn't here any more.";

impl Coordinate {
    pub async fn account_with_email(&self, email: &str) -> HouseholdResult<Option<Account>> {
        let email = email.trim().to_lowercase();
        let stored = account_with_email(&*self.database.lock().await, &email).await?;
        Ok(stored.map(|stored| stored.account))
    }

    pub async fn sign_in_confirmed_elsewhere(
        &self,
        account_id: &str,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignInOutcome> {
        let connection = self.database.lock().await;
        if account_with_id(&connection, account_id).await?.is_none() {
            return Err(HouseholdError::NotSignedIn(NO_SUCH_ACCOUNT.into()));
        }
        self.after_right_password(&connection, account_id, from.device)
            .await
    }

    pub async fn sign_up_confirmed_elsewhere(
        &self,
        name: &str,
        email: &str,
        from: ComingFrom<'_>,
    ) -> HouseholdResult<SignedInSession> {
        let email = tidy_email(email)?;
        let name = tidy_name(name, "Tell us your name")?;
        let unknown_password = random_token();
        let new_account = NewAccount {
            name: &name,
            email: &email,
            password: &unknown_password,
        };
        self.make_account(new_account, from.device).await
    }
}
