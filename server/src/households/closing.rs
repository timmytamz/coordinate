use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

impl Coordinate {
    pub async fn delete_household(
        &self,
        household: &Household,
        actor: &Actor,
        typed_name: &str,
    ) -> HouseholdResult<()> {
        self.add_ons.household_closing(self, household.id()).await?;
        household.delete(actor, typed_name).await?;
        self.add_ons.household_deleted(self, household.id()).await
    }
}
