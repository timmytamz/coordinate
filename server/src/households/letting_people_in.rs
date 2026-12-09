use super::management::require_owner;
use super::model::{InviteLink, NewJoinCode};
use crate::asking_first::big_actions::{making_a_join_code, making_an_invite_link};
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

impl Coordinate {
    pub async fn invite_link_asked_for_by(
        &self,
        household: &Household,
        actor: &Actor,
    ) -> HouseholdResult<InviteLink> {
        require_owner(actor)?;
        household
            .ask_first(actor, &making_an_invite_link(&household.name().await?))
            .await?;
        self.invite_link(household.id(), &actor.member.name).await
    }

    pub async fn join_code_asked_for_by(
        &self,
        household: &Household,
        actor: &Actor,
    ) -> HouseholdResult<NewJoinCode> {
        require_owner(actor)?;
        household
            .ask_first(actor, &making_a_join_code(&household.name().await?))
            .await?;
        self.make_new_join_code(household.id()).await
    }
}
