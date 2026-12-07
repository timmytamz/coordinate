use std::sync::atomic::Ordering;

use libsql::Connection;

use super::model::{SeatName, StoredSeat, WakeReason};
use super::prices::agent_name;
use super::rules::{MOST_AGENT_REPLIES_IN_A_ROW, mentions_of};
use super::plan_store::{mark_plan_wakes_answered, plans_in};
use super::store::{queue_wakeup, seats_in};
use crate::agentic_messaging::log_store::write_log_entry;
use crate::agentic_messaging::model::{Author, LogEntry, StoredMessage, TaskState};
use crate::agentic_messaging::rules::{is_same_agent, task_state};
use crate::agentic_messaging::store::messages_in;
use crate::household::Household;
use crate::platform::errors::HouseholdResult;

const AGENTS_PAUSED: &str =
    "was not passed on: 6 agent replies in a row, so agents pause here until a person replies";

pub struct Written<'written> {
    pub thread: &'written StoredMessage,
    pub writer: &'written Author,
    pub text: &'written str,
    pub starts_the_thread: bool,
}

pub fn seat_author(seat: &StoredSeat) -> Author {
    author_for(seat.seat, &seat.member_id, &seat.member_name)
}

fn author_for(seat: SeatName, member_id: &str, member_name: &str) -> Author {
    Author {
        member_id: member_id.to_string(),
        member_name: member_name.to_string(),
        agent: Some(agent_name(seat).to_string()),
    }
}

struct Waker {
    seat: SeatName,
    author: Author,
}

fn agent_replies_in_a_row(conversation: &[StoredMessage]) -> usize {
    conversation
        .iter()
        .rev()
        .take_while(|message| message.author.agent.is_some())
        .count()
}

fn has_taken_part(waker: &Waker, conversation: &[StoredMessage]) -> bool {
    conversation
        .iter()
        .any(|message| is_same_agent(&message.author, &waker.author))
}

fn who_to_wake(
    wakers: &[Waker],
    written: &Written<'_>,
    conversation: &[StoredMessage],
) -> Vec<(SeatName, WakeReason)> {
    let others: Vec<&Waker> = wakers
        .iter()
        .filter(|waker| !is_same_agent(&waker.author, written.writer))
        .collect();
    let mentioned: Vec<(SeatName, WakeReason)> = others
        .iter()
        .filter(|waker| mentions_of(written.text, agent_name(waker.seat)))
        .map(|waker| (waker.seat, WakeReason::Mentioned))
        .collect();
    if !mentioned.is_empty() {
        return mentioned;
    }
    if written.thread.is_task && written.starts_the_thread {
        return others
            .first()
            .map(|waker| vec![(waker.seat, WakeReason::Task)])
            .unwrap_or_default();
    }
    if written.writer.agent.is_some() {
        return Vec::new();
    }
    others
        .iter()
        .filter(|waker| has_taken_part(waker, conversation))
        .map(|waker| (waker.seat, WakeReason::Conversation))
        .collect()
}

async fn wakers_in(connection: &Connection, household_id: &str) -> HouseholdResult<Vec<Waker>> {
    let mut wakers: Vec<Waker> = seats_in(connection, household_id)
        .await?
        .into_iter()
        .filter(|seat| !seat.is_paused && !seat.key_stopped_working)
        .map(|seat| Waker {
            seat: seat.seat,
            author: seat_author(&seat),
        })
        .collect();
    for plan in plans_in(connection, household_id).await? {
        let is_new = !wakers.iter().any(|waker| waker.seat == plan.seat);
        if is_new && !plan.stopped_working {
            wakers.push(Waker {
                seat: plan.seat,
                author: author_for(plan.seat, &plan.member_id, &plan.member_name),
            });
        }
    }
    wakers.sort_by_key(|waker| agent_name(waker.seat));
    Ok(wakers)
}

async fn note_answers(
    connection: &Connection,
    household_id: &str,
    written: &Written<'_>,
) -> HouseholdResult<()> {
    for plan in plans_in(connection, household_id).await? {
        let plan_author = author_for(plan.seat, &plan.member_id, &plan.member_name);
        if is_same_agent(&plan_author, written.writer) {
            mark_plan_wakes_answered(connection, household_id, plan.seat, &written.thread.id)
                .await?;
        }
    }
    Ok(())
}

impl Household {
    pub(crate) async fn wake_agents(
        &self,
        connection: &Connection,
        written: Written<'_>,
    ) -> HouseholdResult<()> {
        if written.writer.agent.is_some() {
            note_answers(connection, &self.id, &written).await?;
        }
        let wakers = wakers_in(connection, &self.id).await?;
        let now = self.clock.now();
        if wakers.is_empty()
            || task_state(written.thread, now) == TaskState::WaitingForOk && written.thread.is_task
        {
            return Ok(());
        }
        let conversation: Vec<StoredMessage> = messages_in(connection, &self.id)
            .await?
            .into_iter()
            .filter(|message| {
                message.id == written.thread.id
                    || message.reply_to.as_deref() == Some(&written.thread.id)
            })
            .collect();
        let to_wake = who_to_wake(&wakers, &written, &conversation);
        if to_wake.is_empty() {
            return Ok(());
        }
        if written.writer.agent.is_some()
            && agent_replies_in_a_row(&conversation) >= MOST_AGENT_REPLIES_IN_A_ROW
        {
            let entry = LogEntry {
                household_id: &self.id,
                post_id: Some(&written.thread.id),
                post_title: written.thread.title.as_deref(),
                who: written.writer,
                what: AGENTS_PAUSED,
                at: now,
            };
            return write_log_entry(connection, entry).await;
        }
        for (seat, reason) in to_wake {
            queue_wakeup(connection, &self.id, seat, &written.thread.id, reason, now).await?;
        }
        self.agents_waiting.store(true, Ordering::SeqCst);
        Ok(())
    }
}
