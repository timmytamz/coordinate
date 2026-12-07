use std::sync::atomic::Ordering;

use libsql::Connection;

use super::model::{SeatName, StoredSeat, WakeReason};
use super::prices::agent_name;
use super::rules::{MOST_AGENT_REPLIES_IN_A_ROW, mentions_of};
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
    Author {
        member_id: seat.member_id.clone(),
        member_name: seat.member_name.clone(),
        agent: Some(agent_name(seat.seat).to_string()),
    }
}

fn agent_replies_in_a_row(conversation: &[StoredMessage]) -> usize {
    conversation
        .iter()
        .rev()
        .take_while(|message| message.author.agent.is_some())
        .count()
}

fn has_taken_part(seat: &StoredSeat, conversation: &[StoredMessage]) -> bool {
    let me = seat_author(seat);
    conversation
        .iter()
        .any(|message| is_same_agent(&message.author, &me))
}

fn who_to_wake(
    seats: &[StoredSeat],
    written: &Written<'_>,
    conversation: &[StoredMessage],
) -> Vec<(SeatName, WakeReason)> {
    let others: Vec<&StoredSeat> = seats
        .iter()
        .filter(|seat| !is_same_agent(&seat_author(seat), written.writer))
        .collect();
    let mentioned: Vec<(SeatName, WakeReason)> = others
        .iter()
        .filter(|seat| mentions_of(written.text, agent_name(seat.seat)))
        .map(|seat| (seat.seat, WakeReason::Mentioned))
        .collect();
    if !mentioned.is_empty() {
        return mentioned;
    }
    if written.thread.is_task && written.starts_the_thread {
        return others
            .first()
            .map(|seat| vec![(seat.seat, WakeReason::Task)])
            .unwrap_or_default();
    }
    if written.writer.agent.is_some() {
        return Vec::new();
    }
    others
        .iter()
        .filter(|seat| has_taken_part(seat, conversation))
        .map(|seat| (seat.seat, WakeReason::Conversation))
        .collect()
}

impl Household {
    pub(crate) async fn wake_agents(
        &self,
        connection: &Connection,
        written: Written<'_>,
    ) -> HouseholdResult<()> {
        let seats: Vec<StoredSeat> = seats_in(connection, &self.id)
            .await?
            .into_iter()
            .filter(|seat| !seat.is_paused && !seat.key_stopped_working)
            .collect();
        let now = self.clock.now();
        if seats.is_empty()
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
        let to_wake = who_to_wake(&seats, &written, &conversation);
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
