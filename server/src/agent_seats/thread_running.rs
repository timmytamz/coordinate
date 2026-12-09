use libsql::Connection;

use super::plan_model::{AgentsRunOn, ThreadRunning};
use super::plan_store::{choose_runs_on, chosen_runs_on, plans_in, seats_on_their_way};
use super::store::seats_in;
use crate::asking_first::big_actions::turning_on_paid_replies;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;

const ON_THE_WAY_FOR_MINUTES: i64 = 30;

fn chosen_note(runs_on: AgentsRunOn) -> &'static str {
    match runs_on {
        AgentsRunOn::Subscription => "chose to wake agents on their plans in this thread",
        AgentsRunOn::ApiKey => "chose to pay agents with the API key in this thread",
    }
}

impl Household {
    pub(crate) async fn thread_running(
        &self,
        connection: &Connection,
        thread_id: &str,
    ) -> HouseholdResult<ThreadRunning> {
        let has_plan = plans_in(connection, &self.id)
            .await?
            .iter()
            .any(|plan| !plan.stopped_working);
        let has_key = seats_in(connection, &self.id)
            .await?
            .iter()
            .any(|seat| !seat.is_paused && !seat.key_stopped_working);
        let fallback = match (has_plan, has_key) {
            (true, _) => Some(AgentsRunOn::Subscription),
            (false, true) => Some(AgentsRunOn::ApiKey),
            _ => None,
        };
        let since = self.clock.now() - chrono::Duration::minutes(ON_THE_WAY_FOR_MINUTES);
        Ok(ThreadRunning {
            agents_run_on: chosen_runs_on(connection, &self.id, thread_id)
                .await?
                .or(fallback),
            can_choose_how_agents_run: has_plan && has_key,
            agents_on_their_way: seats_on_their_way(connection, &self.id, thread_id, since).await?,
        })
    }

    pub(crate) async fn save_runs_on(
        &self,
        connection: &Connection,
        thread_id: &str,
        runs_on: Option<AgentsRunOn>,
    ) -> HouseholdResult<()> {
        match runs_on {
            Some(runs_on) => choose_runs_on(connection, &self.id, thread_id, runs_on).await,
            None => Ok(()),
        }
    }

    pub async fn choose_how_agents_run(
        &self,
        actor: &Actor,
        post_id: &str,
        runs_on: AgentsRunOn,
    ) -> HouseholdResult<ThreadRunning> {
        let thread = {
            let connection = self.agentic_connection().await?;
            self.thread_with_id(&connection, post_id).await?
        };
        if runs_on == AgentsRunOn::ApiKey {
            let title = thread.title.as_deref().unwrap_or("a thread");
            self.ask_first(actor, &turning_on_paid_replies(&thread.id, title))
                .await?;
        }
        let connection = self.agentic_connection().await?;
        choose_runs_on(&connection, &self.id, &thread.id, runs_on).await?;
        self.log(&connection, actor, Some(&thread), chosen_note(runs_on))
            .await?;
        self.thread_running(&connection, &thread.id).await
    }
}
