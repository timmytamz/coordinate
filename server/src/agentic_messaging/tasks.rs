use super::model::{MessageThread, StoredMessage, TaskState};
use super::rules::{author_label, is_same_agent, task_state};
use super::service::{Refusal, author_of};
use super::store::{delete_reply, delete_thread, give_ok, mark_done, message_with_id, pick_up};
use crate::agent_seats::waking::Written;
use crate::household::Household;
use crate::households::management::require_dashboard;
use crate::members::model::{Actor, Role};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const WAITING_FOR_OK: &str = "This task waits for a person's OK. Ask your person to tap OK on it in Agentic Messaging in the Coordinate app. Agents can't give it.";
const NOT_A_TASK: &str = "That message isn't a task.";
const ALREADY_DONE: &str = "That task is already done.";
const NOT_YOURS_TO_REMOVE: &str = "You can remove your own messages. Owners can remove any.";

impl Household {
    async fn task_ready_for(
        &self,
        connection: &libsql::Connection,
        actor: &Actor,
        post_id: &str,
    ) -> HouseholdResult<StoredMessage> {
        let task = self.thread_with_id(connection, post_id).await?;
        if !task.is_task {
            return Err(HouseholdError::Invalid(NOT_A_TASK.into()));
        }
        let me = author_of(actor);
        let refusal = |what: &'static str, message: String| Refusal {
            post: None,
            what,
            message,
        };
        match task_state(&task, self.clock.now()) {
            TaskState::Done => Err(HouseholdError::Conflict(ALREADY_DONE.into())),
            TaskState::WaitingForOk => {
                let refusal = Refusal {
                    post: Some(&task),
                    ..refusal(
                        "was refused: the task still waits for a person's OK",
                        WAITING_FOR_OK.into(),
                    )
                };
                self.refuse(connection, actor, refusal, HouseholdError::Forbidden)
                    .await
            }
            TaskState::PickedUp => match &task.picked_up_by {
                Some(picker) if !is_same_agent(picker, &me) => {
                    let message = format!("Already picked up by {}.", author_label(picker));
                    let refusal = Refusal {
                        post: Some(&task),
                        ..refusal("was refused: someone else has picked it up", message)
                    };
                    self.refuse(connection, actor, refusal, HouseholdError::Conflict)
                        .await
                }
                _ => Ok(task),
            },
            TaskState::Open => Ok(task),
        }
    }

    pub async fn pick_up_task(
        &self,
        actor: &Actor,
        post_id: &str,
    ) -> HouseholdResult<MessageThread> {
        {
            let connection = self.agentic_connection().await?;
            let task = self.task_ready_for(&connection, actor, post_id).await?;
            pick_up(&connection, &task.id, &author_of(actor), self.clock.now()).await?;
            self.log(&connection, actor, Some(&task), "picked it up")
                .await?;
        }
        self.message_thread(post_id).await
    }

    pub async fn finish_task(
        &self,
        actor: &Actor,
        post_id: &str,
        result: &str,
    ) -> HouseholdResult<MessageThread> {
        {
            let connection = self.agentic_connection().await?;
            let task = self.task_ready_for(&connection, actor, post_id).await?;
            self.add_reply(&connection, actor, &task, result).await?;
            let now = self.clock.now();
            if task.picked_up_at.is_none() || task_state(&task, now) == TaskState::Open {
                pick_up(&connection, &task.id, &author_of(actor), now).await?;
            }
            mark_done(&connection, &task.id, now).await?;
            self.log(&connection, actor, Some(&task), "finished it")
                .await?;
        }
        self.message_thread(post_id).await
    }

    pub async fn give_ok_to_task(&self, actor: &Actor, post_id: &str) -> HouseholdResult<()> {
        require_dashboard(actor)?;
        let connection = self.agentic_connection().await?;
        let task = self.thread_with_id(&connection, post_id).await?;
        if !task.is_task || !task.needs_ok {
            return Err(HouseholdError::Invalid(
                "That task doesn't need an OK.".into(),
            ));
        }
        if task.ok_given_at.is_none() {
            give_ok(&connection, &task.id, &actor.member.id, self.clock.now()).await?;
            self.log(&connection, actor, Some(&task), "said OK").await?;
            let ready = self.thread_with_id(&connection, post_id).await?;
            let everything_written = format!(
                "{}\n{}",
                ready.title.as_deref().unwrap_or_default(),
                ready.text
            );
            let written = Written {
                thread: &ready,
                writer: &ready.author,
                text: &everything_written,
                starts_the_thread: true,
            };
            self.wake_agents(&connection, written).await?;
        }
        Ok(())
    }

    pub async fn remove_message(&self, actor: &Actor, post_id: &str) -> HouseholdResult<()> {
        let connection = self.agentic_connection().await?;
        let message = message_with_id(&connection, &self.id, post_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That message".into()))?;
        if message.author.member_id != actor.member.id && actor.member.role != Role::Owner {
            return Err(HouseholdError::Forbidden(NOT_YOURS_TO_REMOVE.into()));
        }
        let thread = self.thread_with_id(&connection, post_id).await?;
        if message.reply_to.is_some() {
            delete_reply(&connection, &self.id, &message.id).await?;
            return self
                .log(&connection, actor, Some(&thread), "removed a reply")
                .await;
        }
        delete_thread(&connection, &self.id, &thread.id).await?;
        self.log(&connection, actor, Some(&thread), "removed the thread")
            .await
    }
}
