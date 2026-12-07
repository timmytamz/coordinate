use super::model::{WakeReason, Wakeup};
use super::plan_model::{AgentsRunOn, StoredPlan};
use super::plan_rules::{MOST_PLAN_WAKES_AN_HOUR, plan_name};
use super::plan_store::{chosen_runs_on, note_plan_wake, plan_named, plan_wakes_since, save_plan};
use super::plans::{is_through, plan_lock_label};
use super::prices::agent_name;
use super::ringing::{WakeCall, wake_text};
use super::store::seat_named;
use crate::agentic_messaging::model::TaskState;
use crate::coordinate::Coordinate;
use crate::members::model::{Access, Actor};
use crate::members::store::member_with_id;
use crate::platform::errors::HouseholdResult;
use crate::talk::key_lock::open_key;

const TOO_MANY_WAKES: &str = "it was woken 25 times this hour, the most a scheduled task allows";
const WAKE_FAILED: &str = "the wake didn't go through";
const LINK_STOPPED: &str = "its wake link stopped working";

enum PlanWake {
    Woken,
    NotNeeded,
    NotWoken(&'static str),
}

impl Coordinate {
    pub(super) async fn run_wakeup(
        &self,
        wakeup: &Wakeup,
        stop_by: std::time::Instant,
    ) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let plan = plan_named(&connection, &wakeup.household_id, wakeup.seat)
            .await?
            .filter(|plan| !plan.stopped_working);
        let has_key = seat_named(&connection, &wakeup.household_id, wakeup.seat)
            .await?
            .is_some_and(|seat| !seat.is_paused && !seat.key_stopped_working);
        let chosen = chosen_runs_on(&connection, &wakeup.household_id, &wakeup.thread_id).await?;
        drop(connection);
        let Some(plan) = plan else {
            return self.run_seat(wakeup, stop_by).await;
        };
        if chosen == Some(AgentsRunOn::ApiKey) && has_key {
            return self.run_seat(wakeup, stop_by).await;
        }
        let Some(actor) = self.plan_actor(&plan).await? else {
            return Ok(());
        };
        let household = self.household(&wakeup.household_id);
        let why_not = match self.wake_plan(&plan, wakeup).await? {
            PlanWake::NotWoken(why_not) => why_not,
            PlanWake::NotNeeded => return Ok(()),
            PlanWake::Woken => {
                let note = format!(
                    "was woken on {}. It usually answers within a few minutes",
                    plan_name(plan.way, &plan.member_name)
                );
                return household
                    .log_about_thread(&actor, &wakeup.thread_id, &note)
                    .await;
            }
        };
        let note = if has_key {
            format!("couldn't be woken on the plan, so it answered on the key: {why_not}")
        } else {
            format!("didn't answer: {why_not}. Check its plan in Agents Coordinate runs")
        };
        household
            .log_about_thread(&actor, &wakeup.thread_id, &note)
            .await?;
        if has_key {
            return self.run_seat(wakeup, stop_by).await;
        }
        Ok(())
    }

    async fn plan_actor(&self, plan: &StoredPlan) -> HouseholdResult<Option<Actor>> {
        let member = member_with_id(&*self.database.lock().await, &plan.member_id).await?;
        Ok(member.map(|member| Actor {
            member,
            agent: Some(agent_name(plan.seat).to_string()),
            access: Access::Agent,
        }))
    }

    async fn is_wanted_now(&self, wakeup: &Wakeup) -> HouseholdResult<bool> {
        let thread = self
            .household(&wakeup.household_id)
            .message_thread(&wakeup.thread_id)
            .await?;
        Ok(match thread.post.task.map(|task| task.state) {
            None => true,
            Some(TaskState::WaitingForOk) => false,
            Some(TaskState::Open) => true,
            Some(_) => wakeup.reason != WakeReason::Task,
        })
    }

    async fn mark_plan_stopped(&self, plan: &StoredPlan) -> HouseholdResult<()> {
        let mut stopped = plan.clone();
        stopped.stopped_working = true;
        save_plan(&*self.database.lock().await, &stopped).await
    }

    async fn wake_plan(&self, plan: &StoredPlan, wakeup: &Wakeup) -> HouseholdResult<PlanWake> {
        if !self.is_wanted_now(wakeup).await? {
            return Ok(PlanWake::NotNeeded);
        }
        let now = self.clock.now();
        let hour_ago = now - chrono::Duration::hours(1);
        let wakes = plan_wakes_since(
            &*self.database.lock().await,
            &plan.household_id,
            plan.seat,
            hour_ago,
        )
        .await?;
        if wakes >= MOST_PLAN_WAKES_AN_HOUR {
            return Ok(PlanWake::NotWoken(TOO_MANY_WAKES));
        }
        let label = plan_lock_label(&plan.household_id, plan.seat);
        let Some(secret) = open_key(&self.secret, &label, &plan.sealed_secret) else {
            self.mark_plan_stopped(plan).await?;
            return Ok(PlanWake::NotWoken(LINK_STOPPED));
        };
        let call = WakeCall {
            way: plan.way,
            address: &plan.address,
            secret: &secret,
            text: wake_text(
                agent_name(plan.seat),
                &plan.household_id,
                &wakeup.thread_id,
                wakeup.reason,
            ),
        };
        match self.send_wake(call).await {
            Some(status) if is_through(status) => {
                note_plan_wake(
                    &*self.database.lock().await,
                    &plan.household_id,
                    plan.seat,
                    &wakeup.thread_id,
                    now,
                )
                .await?;
                Ok(PlanWake::Woken)
            }
            Some(401 | 403) => {
                self.mark_plan_stopped(plan).await?;
                Ok(PlanWake::NotWoken(LINK_STOPPED))
            }
            _ => Ok(PlanWake::NotWoken(WAKE_FAILED)),
        }
    }
}
