use super::store::{delete_household, household_with_id, rename_household};
use crate::accounts::rules::tidy_name;
use crate::asking_first::big_actions::{
    deleting_the_household, making_an_owner, removing_a_person,
};
use crate::household::Household;
use crate::members::history_store::hand_over_history;
use crate::members::model::{Access, Actor, Role};
use crate::members::store::{
    change_role, claim_person, mark_left, member_in, owner_count, people_count, remove_member_row,
};
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::rows::stored_time;

const OWNERS_ONLY: &str = "Only an owner can do that";

pub fn require_owner(actor: &Actor) -> HouseholdResult<()> {
    if actor.member.role == Role::Owner {
        Ok(())
    } else {
        Err(HouseholdError::Forbidden(OWNERS_ONLY.into()))
    }
}

fn others_still_here() -> HouseholdError {
    HouseholdError::Conflict(
        "Other people are still in this household. They need to leave first.".into(),
    )
}

pub fn require_dashboard(actor: &Actor) -> HouseholdResult<()> {
    if actor.access == Access::Dashboard {
        Ok(())
    } else {
        Err(HouseholdError::Forbidden("Agents can't do that".into()))
    }
}

impl Household {
    pub async fn name(&self) -> HouseholdResult<String> {
        household_with_id(&*self.database.lock().await, &self.id)
            .await?
            .map(|household| household.name)
            .ok_or_else(|| HouseholdError::NotFound("That household".into()))
    }

    pub async fn rename(&self, actor: &Actor, name: &str) -> HouseholdResult<()> {
        require_owner(actor)?;
        let name = tidy_name(name, "Give your household a name")?;
        rename_household(&*self.database.lock().await, &self.id, &name).await
    }

    pub async fn remove_member(&self, actor: &Actor, member_id: &str) -> HouseholdResult<()> {
        require_owner(actor)?;
        if member_id == actor.member.id {
            return invalid("To leave, use Leave instead");
        }
        let member = member_in(&*self.database.lock().await, &self.id, member_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That person".into()))?;
        if member.role == Role::Owner {
            return Err(HouseholdError::Forbidden(
                "Owners can't remove another owner".into(),
            ));
        }
        let removing = removing_a_person(&member.id, &member.name, &self.name().await?);
        self.ask_first(actor, &removing).await?;
        mark_left(
            &*self.database.lock().await,
            member_id,
            &stored_time(self.clock.now()),
        )
        .await
    }

    pub async fn make_owner(&self, actor: &Actor, member_id: &str) -> HouseholdResult<()> {
        require_owner(actor)?;
        let person = member_in(&*self.database.lock().await, &self.id, member_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That person".into()))?;
        if person.account_id.is_none() {
            return Err(HouseholdError::Conflict(format!(
                "{} hasn't joined with an account yet, so they can't be an owner",
                person.name
            )));
        }
        self.ask_first(actor, &making_an_owner(&person.id, &person.name))
            .await?;
        change_role(&*self.database.lock().await, member_id, Role::Owner).await
    }

    pub async fn leave(&self, actor: &Actor) -> HouseholdResult<()> {
        let name = self.name().await?;
        let connection = self.database.lock().await;
        let transaction = connection.transaction().await?;
        let people = people_count(&transaction, &self.id).await?;
        if people == 1 {
            return Err(HouseholdError::Conflict(format!(
                "You're the last person in {name}. Delete the household instead."
            )));
        }
        let is_only_owner =
            actor.member.role == Role::Owner && owner_count(&transaction, &self.id).await? == 1;
        if is_only_owner {
            return Err(HouseholdError::Conflict(format!(
                "You're the only owner of {name}. Make someone else an owner, then you can leave."
            )));
        }
        mark_left(
            &transaction,
            &actor.member.id,
            &stored_time(self.clock.now()),
        )
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn ask_before_deleting(
        &self,
        actor: &Actor,
        typed_name: &str,
    ) -> HouseholdResult<()> {
        require_owner(actor)?;
        let name = self.name().await?;
        if typed_name.trim() != name {
            return invalid("Type the household's name exactly to delete it");
        }
        if people_count(&*self.database.lock().await, &self.id).await? > 1 {
            return Err(others_still_here());
        }
        self.ask_first(actor, &deleting_the_household(&name)).await
    }

    pub async fn delete(&self, actor: &Actor) -> HouseholdResult<()> {
        require_owner(actor)?;
        let connection = self.database.lock().await;
        let transaction = connection.transaction().await?;
        if people_count(&transaction, &self.id).await? > 1 {
            return Err(others_still_here());
        }
        delete_household(&transaction, &self.id).await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn claim_person(&self, actor: &Actor, member_id: &str) -> HouseholdResult<()> {
        require_dashboard(actor)?;
        let account_id = actor
            .member
            .account_id
            .clone()
            .ok_or(HouseholdError::Unauthorised)?;
        let connection = self.database.lock().await;
        let transaction = connection.transaction().await?;
        let person = member_in(&transaction, &self.id, member_id)
            .await?
            .filter(|person| person.account_id.is_none())
            .ok_or_else(|| HouseholdError::NotFound("That person".into()))?;
        hand_over_history(&transaction, &self.id, &actor.member.id, &person.id).await?;
        remove_member_row(&transaction, &actor.member.id).await?;
        claim_person(&transaction, &person.id, &account_id, actor.member.role).await?;
        transaction.commit().await?;
        Ok(())
    }
}
