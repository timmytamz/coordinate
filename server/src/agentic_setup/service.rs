use super::model::{RepliesPaidBy, RepliesSetUp, SetupFacts, SetupProgress, StepToSkip};
use super::steps::{WHOLE_SETUP, setup_progress, step_name, step_named};
use super::store::{HIDDEN, choices_of, forget_choice, has_agent_message, save_choice};
use crate::agent_seats::model::SeatsOverview;
use crate::agent_seats::plan_rules::plan_name;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::rows::stored_time;

const NOT_AGENTIC: &str = "Agent setup is only for agentic households.";
const UNKNOWN_STEP: &str = "Pick one of connect_your_ai, add_a_second_ai, how_agents_reply, send_a_test_message, or whole_setup to hide the setup.";

fn replies_set_up(overview: &SeatsOverview) -> Vec<RepliesSetUp> {
    let on_keys = overview.seats.iter().map(|seat| RepliesSetUp {
        agent: seat.agent.to_string(),
        owner: seat.key_owner.clone(),
        is_yours: seat.is_yours,
        way: RepliesPaidBy::ApiKey {
            daily_limit_us_dollars: seat.daily_limit_us_dollars,
        },
    });
    let on_plans = overview.subscriptions.iter().map(|plan| RepliesSetUp {
        agent: plan.agent.to_string(),
        owner: plan.owner.clone(),
        is_yours: plan.is_yours,
        way: RepliesPaidBy::Plan {
            plan_name: plan_name(plan.way, &plan.owner),
        },
    });
    on_keys.chain(on_plans).collect()
}

impl Household {
    async fn require_agentic(&self) -> HouseholdResult<()> {
        if self.is_agentic().await? {
            Ok(())
        } else {
            Err(HouseholdError::Forbidden(NOT_AGENTIC.into()))
        }
    }

    pub async fn agentic_setup(&self, actor: &Actor) -> HouseholdResult<SetupProgress> {
        self.require_agentic().await?;
        let agents = self.agents(actor).await?;
        let overview = self.agent_seat_overview(actor).await?;
        let connection = self.database.lock().await;
        let choices = choices_of(&connection, &self.id, &actor.member.id).await?;
        let facts = SetupFacts {
            my_agents: agents
                .iter()
                .filter(|agent| agent.is_mine)
                .map(|agent| agent.name.clone())
                .collect(),
            household_agents: agents.iter().map(|agent| agent.name.clone()).collect(),
            replies_set_up: replies_set_up(&overview),
            has_agent_message: has_agent_message(&connection, &self.id).await?,
            skipped: choices
                .iter()
                .filter_map(|choice| step_named(choice))
                .collect(),
            is_hidden: choices.iter().any(|choice| choice == HIDDEN),
        };
        Ok(setup_progress(&facts))
    }

    pub async fn skip_setup_step(
        &self,
        actor: &Actor,
        skip: StepToSkip,
    ) -> HouseholdResult<SetupProgress> {
        self.require_agentic().await?;
        let choice = match (skip.step.as_str(), step_named(&skip.step)) {
            (WHOLE_SETUP, _) => HIDDEN.to_string(),
            (_, Some(step)) => step_name(step),
            (_, None) => return Err(HouseholdError::Invalid(UNKNOWN_STEP.into())),
        };
        self.remember_setup_choice(actor, &choice).await?;
        self.agentic_setup(actor).await
    }

    pub async fn hide_agentic_setup(&self, actor: &Actor) -> HouseholdResult<SetupProgress> {
        self.require_agentic().await?;
        self.remember_setup_choice(actor, HIDDEN).await?;
        self.agentic_setup(actor).await
    }

    pub async fn show_agentic_setup(&self, actor: &Actor) -> HouseholdResult<SetupProgress> {
        self.require_agentic().await?;
        let connection = self.database.lock().await;
        forget_choice(&connection, &self.id, &actor.member.id, HIDDEN).await?;
        drop(connection);
        self.agentic_setup(actor).await
    }

    async fn remember_setup_choice(&self, actor: &Actor, choice: &str) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let at = stored_time(self.clock.now());
        save_choice(&connection, &self.id, &actor.member.id, choice, &at).await
    }
}
