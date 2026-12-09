use super::model::{Account, AccountDeletion};
use super::store::delete_account;
use crate::coordinate::Coordinate;
use crate::households::store::{delete_household, household_with_id};
use crate::members::model::Role;
use crate::members::store::{forget_account, memberships_of, owner_count, people_count};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::stored_time;
use crate::security_activity::store::forget_activity_of;
use crate::two_step::store::forget_two_step_of;

impl Coordinate {
    async fn households_only_this_account_is_in(
        &self,
        account: &Account,
    ) -> HouseholdResult<Vec<String>> {
        let connection = self.database.lock().await;
        let mut households = Vec::new();
        for membership in memberships_of(&connection, &account.id).await? {
            if people_count(&connection, &membership.household_id).await? == 1 {
                households.push(membership.household_id);
            }
        }
        Ok(households)
    }

    pub async fn delete_account(
        &self,
        account: &Account,
        deletion: AccountDeletion,
    ) -> HouseholdResult<()> {
        self.confirm_password(account, &deletion.password).await?;
        self.confirm_code_if_two_step_is_on(account, deletion.code.as_deref())
            .await?;
        self.remove_account(account).await
    }

    pub async fn remove_account(&self, account: &Account) -> HouseholdResult<()> {
        let households_going = self.households_only_this_account_is_in(account).await?;
        let team_copies = self.team_copies_of_account(&account.id).await?;
        for household_id in &households_going {
            self.add_ons.household_closing(self, household_id).await?;
        }
        let connection = self.database.lock().await;
        let transaction = connection.transaction().await?;
        for membership in memberships_of(&transaction, &account.id).await? {
            let people = people_count(&transaction, &membership.household_id).await?;
            if people == 1 {
                delete_household(&transaction, &membership.household_id).await?;
                continue;
            }
            let is_only_owner = membership.role == Role::Owner
                && owner_count(&transaction, &membership.household_id).await? == 1;
            if is_only_owner {
                let name = household_with_id(&transaction, &membership.household_id)
                    .await?
                    .map(|household| household.name)
                    .unwrap_or_default();
                return Err(HouseholdError::Conflict(format!(
                    "You're the only owner of {name}. Make someone else an owner first."
                )));
            }
        }
        forget_account(&transaction, &account.id, &stored_time(self.clock.now())).await?;
        forget_two_step_of(&transaction, &account.id).await?;
        forget_activity_of(&transaction, &account.id).await?;
        delete_account(&transaction, &account.id).await?;
        transaction.commit().await?;
        drop(connection);
        self.withdraw_team_copies(team_copies).await;
        self.forget_board_votes_of(&account.id).await;
        for household_id in &households_going {
            self.add_ons.household_deleted(self, household_id).await?;
        }
        self.add_ons.account_deleting(self, &account.id).await
    }
}
