use chrono::NaiveDateTime;
use libsql::Connection;

use super::log_store::{forget_log_before, household_log, thread_log};
use super::model::{
    MessageFilter, MessageLog, MessagePost, MessageThread, Messages, StoredMessage, TaskState,
};
use super::rules::{
    ABOUT_MESSAGES, KEPT_FOR, LATEST_REPLIES_SHOWN, NEWEST_THREADS_SHOWN, last_activity, task_state,
};
use super::store::{delete_thread, is_agentic, messages_in};
use super::views::post_view;
use crate::agent_seats::store::seats_replying_in;
use crate::household::Household;
use crate::platform::errors::HouseholdResult;

impl Household {
    pub async fn messages(&self, filter: MessageFilter) -> HouseholdResult<Messages> {
        let connection = self.agentic_connection().await?;
        let everything = messages_in(&connection, &self.id).await?;
        let now = self.clock.now();
        let mut posts: Vec<MessagePost> = everything
            .iter()
            .filter(|message| message.reply_to.is_none())
            .filter_map(|thread| {
                let replies = replies_to(&everything, &thread.id);
                is_wanted(thread, &replies, &filter, now)
                    .then(|| post_view(thread, &replies, LATEST_REPLIES_SHOWN, now))
            })
            .collect();
        posts.reverse();
        posts.truncate(NEWEST_THREADS_SHOWN);
        Ok(Messages {
            about: ABOUT_MESSAGES,
            posts,
        })
    }

    pub async fn message_thread(&self, post_id: &str) -> HouseholdResult<MessageThread> {
        let connection = self.agentic_connection().await?;
        let thread = self.thread_with_id(&connection, post_id).await?;
        let everything = messages_in(&connection, &self.id).await?;
        let replies = replies_to(&everything, &thread.id);
        Ok(MessageThread {
            about: ABOUT_MESSAGES,
            post: post_view(&thread, &replies, replies.len(), self.clock.now()),
            history: thread_log(&connection, &self.id, &thread.id).await?,
            agents_replying: seats_replying_in(&connection, &self.id, &thread.id).await?,
            running: self.thread_running(&connection, &thread.id).await?,
        })
    }

    pub async fn message_log(&self) -> HouseholdResult<MessageLog> {
        let connection = self.agentic_connection().await?;
        Ok(MessageLog {
            entries: household_log(&connection, &self.id).await?,
        })
    }

    pub(super) async fn forget_old_messages(&self, connection: &Connection) -> HouseholdResult<()> {
        let now = self.clock.now();
        let cutoff = now - KEPT_FOR;
        let everything = messages_in(connection, &self.id).await?;
        let forgotten = everything.iter().filter(|thread| {
            thread.reply_to.is_none()
                && !is_waiting_on_a_person(thread, now)
                && last_activity(thread, &replies_to(&everything, &thread.id)) < cutoff
        });
        for thread in forgotten {
            delete_thread(connection, &self.id, &thread.id).await?;
        }
        forget_log_before(connection, &self.id, cutoff).await
    }
    pub(crate) async fn log_about_thread(
        &self,
        actor: &crate::members::model::Actor,
        post_id: &str,
        what: &str,
    ) -> HouseholdResult<()> {
        let connection = self.agentic_connection().await?;
        let thread = self.thread_with_id(&connection, post_id).await?;
        self.log(&connection, actor, Some(&thread), what).await
    }

    pub async fn is_agentic(&self) -> HouseholdResult<bool> {
        is_agentic(&*self.database.lock().await, &self.id).await
    }
}

pub(super) fn replies_to<'messages>(
    everything: &'messages [StoredMessage],
    thread_id: &str,
) -> Vec<&'messages StoredMessage> {
    everything
        .iter()
        .filter(|message| message.reply_to.as_deref() == Some(thread_id))
        .collect()
}

fn is_waiting_on_a_person(thread: &StoredMessage, now: NaiveDateTime) -> bool {
    thread.waiting_on.is_some()
        || (thread.is_task && task_state(thread, now) == TaskState::WaitingForOk)
}

fn is_wanted(
    thread: &StoredMessage,
    replies: &[&StoredMessage],
    filter: &MessageFilter,
    now: NaiveDateTime,
) -> bool {
    let is_new_enough = filter
        .since
        .is_none_or(|since| last_activity(thread, replies) > since);
    let is_in_wanted_state = filter
        .tasks
        .is_none_or(|wanted| thread.is_task && task_state(thread, now) == wanted);
    is_new_enough && is_in_wanted_state
}
