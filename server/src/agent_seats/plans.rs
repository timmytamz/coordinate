use super::model::SeatName;
use super::plan_model::{PlanDraft, PlanView, StoredPlan};
use super::plan_rules::{MOST_PLAN_WAKES_AN_HOUR, checked_plan, what_it_wakes};
use super::plan_store::{forget_plan, plan_named, plan_wakes_since, plans_in, save_plan};
use super::prices::agent_name;
use super::ringing::{WakeCall, test_wake_text, wake_ask};
use super::rules::may_change_plan;
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::members::access::HouseholdAccess;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::talk::key_lock::seal_key;
use crate::talk::link_service::require_the_person;

const TEST_WAKE_FAILED: &str = "The test wake didn't go through. Check the link or address and the token or key, then try again.";

pub fn is_through(status: u16) -> bool {
    (200..300).contains(&status)
}

pub fn plan_lock_label(household_id: &str, seat: SeatName) -> String {
    format!("agent plan {household_id} {}", agent_name(seat))
}

impl Coordinate {
    pub(crate) async fn send_wake(&self, call: WakeCall<'_>) -> Option<u16> {
        self.ai
            .ask(wake_ask(call))
            .await
            .map(|answer| answer.status)
    }

    pub async fn set_up_agent_plan(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
        draft: PlanDraft,
    ) -> HouseholdResult<super::model::SeatsOverview> {
        require_the_person(&access.actor)?;
        let household_id = &access.household.id;
        if let Some(existing) = plan_named(&*self.database.lock().await, household_id, seat).await?
        {
            may_change_plan(&access.actor, &existing)?;
        }
        let checked = checked_plan(seat, &draft)?;
        let call = WakeCall {
            way: checked.way,
            address: &checked.address,
            secret: &checked.secret,
            text: test_wake_text(),
        };
        if !self.send_wake(call).await.is_some_and(is_through) {
            return Err(HouseholdError::Invalid(TEST_WAKE_FAILED.into()));
        }
        let stored = StoredPlan {
            household_id: household_id.clone(),
            seat,
            member_id: access.actor.member.id.clone(),
            member_name: access.actor.member.name.clone(),
            way: checked.way,
            sealed_secret: seal_key(
                &self.secret,
                &plan_lock_label(household_id, seat),
                &checked.secret,
            ),
            address: checked.address,
            stopped_working: false,
            added_at: self.clock.now(),
        };
        save_plan(&*self.database.lock().await, &stored).await?;
        self.agent_seats(access).await
    }

    pub async fn remove_agent_plan(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
    ) -> HouseholdResult<()> {
        require_the_person(&access.actor)?;
        let connection = self.database.lock().await;
        let stored = plan_named(&connection, &access.household.id, seat)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That plan".into()))?;
        may_change_plan(&access.actor, &stored)?;
        forget_plan(&connection, &access.household.id, seat).await
    }
}

impl Household {
    pub(crate) async fn plan_views(&self, actor: &Actor) -> HouseholdResult<Vec<PlanView>> {
        let connection = self.database.lock().await;
        let hour_ago = self.clock.now() - chrono::Duration::hours(1);
        let mut views = Vec::new();
        for plan in plans_in(&connection, &self.id).await? {
            views.push(PlanView {
                name: plan.seat,
                agent: agent_name(plan.seat),
                way: plan.way,
                is_yours: plan.member_id == actor.member.id,
                wakes: what_it_wakes(plan.way, &plan.address),
                owner: plan.member_name,
                stopped_working: plan.stopped_working,
                wakes_this_hour: plan_wakes_since(&connection, &self.id, plan.seat, hour_ago)
                    .await?,
                most_wakes_an_hour: MOST_PLAN_WAKES_AN_HOUR,
                added_at: plan.added_at,
            });
        }
        Ok(views)
    }
}
