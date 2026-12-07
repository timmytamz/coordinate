use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::model::{StoredSeat, WakeReason, Wakeup};
use super::prices::{agent_name, cost_in_micro_dollars, in_us_dollars};
use super::prompt::{seat_opening, seat_system_prompt};
use super::setting_up::key_lock_label;
use super::store::{
    add_spending, claim_next_wakeup, drop_stuck_wakeups, finish_wakeup, note_reply_cost, save_seat,
    seat_named, spending_on,
};
use crate::agentic_messaging::model::TaskState;
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::mcp::agent_context::AgentContext;
use crate::members::model::{Access, Actor};
use crate::members::store::member_with_id;
use crate::platform::errors::{AI_LINK_BROKEN, HouseholdError, HouseholdResult};
use crate::talk::key_lock::open_key;
use crate::talk::model::{AiConnection, WhoCanTap};
use crate::talk::tool_loop::{TurnPlan, run_turn};

const TIME_FOR_ALL_AGENTS: Duration = Duration::from_secs(240);
const TIME_FOR_ONE_AGENT: Duration = Duration::from_secs(150);
const STUCK_AFTER_MINUTES: i64 = 10;
const SEAT_NETWORK: &str = "agent seat";

struct SeatRun<'run> {
    household: Household,
    seat: StoredSeat,
    actor: Actor,
    wakeup: &'run Wakeup,
}

impl Coordinate {
    pub fn agents_are_waiting(&self) -> bool {
        self.agents_waiting.load(Ordering::SeqCst)
    }

    pub async fn run_waiting_agents(&self) {
        self.agents_waiting.store(false, Ordering::SeqCst);
        let started = Instant::now();
        if let Err(problem) = self.drop_stuck_agents().await {
            eprintln!("Couldn't tidy agent runs: {problem}");
        }
        while started.elapsed() < TIME_FOR_ALL_AGENTS {
            let claimed = claim_next_wakeup(&*self.database.lock().await, self.clock.now()).await;
            let wakeup = match claimed {
                Ok(Some(wakeup)) => wakeup,
                Ok(None) => return,
                Err(problem) => return eprintln!("Couldn't start an agent: {problem}"),
            };
            let stop_by = (started + TIME_FOR_ALL_AGENTS).min(Instant::now() + TIME_FOR_ONE_AGENT);
            if let Err(problem) = self.run_wakeup(&wakeup, stop_by).await {
                eprintln!("An agent run stopped: {problem}");
            }
            if let Err(problem) = finish_wakeup(&*self.database.lock().await, &wakeup.id).await {
                return eprintln!("Couldn't finish an agent run: {problem}");
            }
        }
    }

    async fn drop_stuck_agents(&self) -> HouseholdResult<()> {
        let cutoff = self.clock.now() - chrono::Duration::minutes(STUCK_AFTER_MINUTES);
        drop_stuck_wakeups(&*self.database.lock().await, cutoff).await
    }

    async fn seat_run<'run>(&self, wakeup: &'run Wakeup) -> HouseholdResult<Option<SeatRun<'run>>> {
        let connection = self.database.lock().await;
        let Some(seat) = seat_named(&connection, &wakeup.household_id, wakeup.seat).await? else {
            return Ok(None);
        };
        let Some(member) = member_with_id(&connection, &seat.member_id).await? else {
            return Ok(None);
        };
        if seat.is_paused || seat.key_stopped_working {
            return Ok(None);
        }
        let actor = Actor {
            member,
            agent: Some(agent_name(seat.seat).to_string()),
            access: Access::Agent,
        };
        Ok(Some(SeatRun {
            household: self.household(&wakeup.household_id),
            seat,
            actor,
            wakeup,
        }))
    }

    pub(super) async fn run_seat(&self, wakeup: &Wakeup, stop_by: Instant) -> HouseholdResult<()> {
        let Some(run) = self.seat_run(wakeup).await? else {
            return Ok(());
        };
        let today = self.clock.now().date();
        let spending = spending_on(
            &*self.database.lock().await,
            &run.seat.household_id,
            run.seat.seat,
            today,
        )
        .await?;
        if spending.spent_micro_dollars >= run.seat.daily_limit_micro_dollars {
            let note = format!(
                "didn't answer: its daily limit of US${:.2} is reached. It answers again tomorrow, or raise the limit",
                in_us_dollars(run.seat.daily_limit_micro_dollars)
            );
            return run
                .household
                .log_about_thread(&run.actor, &wakeup.thread_id, &note)
                .await;
        }
        if !self.ready_for_task(&run).await? {
            return Ok(());
        }
        let outcome = self.ask_seat(&run, stop_by).await;
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(problem) => return self.note_trouble(&run, problem).await,
        };
        let cost = cost_in_micro_dollars(&run.seat.model, outcome.usage);
        add_spending(
            &*self.database.lock().await,
            &run.seat.household_id,
            run.seat.seat,
            today,
            cost,
        )
        .await?;
        let text = outcome.text.trim();
        if text.is_empty() {
            return Ok(());
        }
        if let Ok(posted) = run
            .household
            .reply_to_message(&run.actor, &wakeup.thread_id, text)
            .await
        {
            note_reply_cost(
                &*self.database.lock().await,
                &run.seat.household_id,
                &posted.id,
                cost,
            )
            .await?;
        }
        Ok(())
    }

    async fn ready_for_task(&self, run: &SeatRun<'_>) -> HouseholdResult<bool> {
        let thread = run.household.message_thread(&run.wakeup.thread_id).await?;
        let Some(task) = thread.post.task else {
            return Ok(true);
        };
        match task.state {
            TaskState::Open => {
                run.household
                    .pick_up_task(&run.actor, &run.wakeup.thread_id)
                    .await?;
                Ok(true)
            }
            TaskState::WaitingForOk => Ok(false),
            _ => Ok(run.wakeup.reason != WakeReason::Task),
        }
    }

    async fn ask_seat(
        &self,
        run: &SeatRun<'_>,
        stop_by: Instant,
    ) -> HouseholdResult<crate::talk::model::TurnOutcome> {
        let label = key_lock_label(&run.seat.household_id, run.seat.seat);
        let key = open_key(&self.secret, &label, &run.seat.sealed_key).ok_or_else(|| {
            HouseholdError::AiTrouble {
                code: AI_LINK_BROKEN,
                message: "The key can't be read any more.".into(),
            }
        })?;
        let connection = AiConnection {
            provider: run.seat.provider,
            model: run.seat.model.clone(),
            key,
            address: None,
        };
        let thread = run.household.message_thread(&run.wakeup.thread_id).await?;
        let household_name = run.household.name().await.unwrap_or_default();
        let context = AgentContext {
            coordinate: self.clone(),
            household: run.household.clone(),
            actor: run.actor.clone(),
            network: SEAT_NETWORK.into(),
        };
        run_turn(TurnPlan {
            transport: &*self.ai,
            connection: &connection,
            context: &context,
            system: seat_system_prompt(
                agent_name(run.seat.seat),
                &run.seat.member_name,
                &household_name,
                &self.clock.now().date().to_string(),
            ),
            opening: seat_opening(run.wakeup.reason, &serde_json::to_string(&thread)?),
            who_can_tap: WhoCanTap::NobodyHere,
            stop_by: Some(stop_by),
        })
        .await
    }

    async fn note_trouble(
        &self,
        run: &SeatRun<'_>,
        problem: HouseholdError,
    ) -> HouseholdResult<()> {
        let note = match &problem {
            HouseholdError::AiTrouble { code, .. } if *code == AI_LINK_BROKEN => {
                let mut seat = run.seat.clone();
                seat.key_stopped_working = true;
                save_seat(&*self.database.lock().await, &seat).await?;
                "didn't answer: its key stopped working. Add a new key in Agents Coordinate runs"
            }
            HouseholdError::AiTrouble { .. } => {
                "didn't answer: the AI company had a problem or is out of credit"
            }
            _ => "didn't answer: something went wrong",
        };
        run.household
            .log_about_thread(&run.actor, &run.wakeup.thread_id, note)
            .await
    }
}
