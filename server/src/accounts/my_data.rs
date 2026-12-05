use super::model::{Account, MyAccount, MyData, MyHouseholdData};
use crate::coordinate::Coordinate;
use crate::feedback::store::feedback_from;
use crate::households::store::household_with_id;
use crate::members::store::memberships_of;
use crate::oauth::connection_store::connected_apps_of;
use crate::platform::errors::HouseholdResult;

impl Coordinate {
    pub async fn my_data(&self, account: &Account, this_session: &str) -> HouseholdResult<MyData> {
        let households = self.my_household_data(account).await?;
        Ok(MyData {
            account: MyAccount {
                name: account.name.clone(),
                email: account.email.clone(),
            },
            two_step: self.two_step_status(account).await?,
            households,
            devices: self.signed_in_devices(account, this_session).await?,
            security_activity: self.security_activity(account).await?,
        })
    }

    async fn my_household_data(&self, account: &Account) -> HouseholdResult<Vec<MyHouseholdData>> {
        let connection = self.database.lock().await;
        let mut households = Vec::new();
        for membership in memberships_of(&connection, &account.id).await? {
            let name = household_with_id(&connection, &membership.household_id)
                .await?
                .map(|household| household.name)
                .unwrap_or_default();
            households.push(MyHouseholdData {
                name,
                role: membership.role,
                connected_apps: connected_apps_of(&connection, &membership.id).await?,
                feedback: feedback_from(&connection, &membership.id).await?,
            });
        }
        Ok(households)
    }
}
