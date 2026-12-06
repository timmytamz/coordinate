use super::ideas_board::board_voter;
use super::sharing_store::{TeamCopy, team_copies_of_account, team_copies_of_household};
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;

impl Coordinate {
    pub(crate) async fn team_copies_of_account(
        &self,
        account_id: &str,
    ) -> HouseholdResult<Vec<TeamCopy>> {
        team_copies_of_account(&*self.database.lock().await, account_id).await
    }

    pub(crate) async fn team_copies_of_household(
        &self,
        household_id: &str,
    ) -> HouseholdResult<Vec<TeamCopy>> {
        team_copies_of_household(&*self.database.lock().await, household_id).await
    }

    pub(crate) async fn withdraw_team_copies(&self, copies: Vec<TeamCopy>) {
        for copy in &copies {
            let _best_effort = self
                .team_delivery
                .withdraw(&copy.team_address, &copy.receipt)
                .await;
        }
    }

    pub(crate) async fn forget_board_votes_of(&self, account_id: &str) {
        let _best_effort = self
            .team_delivery
            .forget_voter(&board_voter(&self.secret, account_id))
            .await;
    }
}
