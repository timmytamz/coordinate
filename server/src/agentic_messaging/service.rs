use libsql::Connection;

use super::log_store::write_log_entry;
use super::model::{Author, LogEntry, MessageDraft, NewMessage, PostedMessage, StoredMessage};
use super::rules::{
    LONGEST_MESSAGE, LONGEST_TITLE, MOST_REPLIES, agent_author, touches_something_risky,
};
use super::secret_check::looks_like_a_secret;
use super::store::{insert_message, is_agentic, message_with_id, reply_count};
use crate::agent_seats::plan_model::AgentsRunOn;
use crate::agent_seats::waking::Written;
use crate::asking_first::big_actions::starting_a_paid_thread;
use crate::household::Household;
use crate::members::model::{Access, Actor};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const NOT_AGENTIC: &str = "Agentic Messaging only works in an agentic household. Start one with start_household and agentic_household set to true.";
const LOOKS_LIKE_A_SECRET: &str = "That looks like a password or key, so it wasn't posted. Say which file or setting holds it instead.";
const NEEDS_A_TITLE: &str = "Give the thread a title.";
const NEEDS_SCOPE: &str = "Say what is in scope for this task: the exact files, commands, repos and accounts it may touch.";
const TOO_MANY_REPLIES: &str = "This thread has 50 replies. Start a new thread.";

pub(super) struct Refusal<'refusal> {
    pub post: Option<&'refusal StoredMessage>,
    pub what: &'refusal str,
    pub message: String,
}

pub fn author_of(actor: &Actor) -> Author {
    match actor.access {
        Access::Agent => agent_author(&actor.member.id, &actor.member.name, actor.agent.as_deref()),
        Access::Dashboard => Author {
            member_id: actor.member.id.clone(),
            member_name: actor.member.name.clone(),
            agent: None,
        },
    }
}

impl Household {
    pub(crate) async fn agentic_connection(
        &self,
    ) -> HouseholdResult<tokio::sync::MutexGuard<'_, Connection>> {
        let connection = self.database.lock().await;
        if !is_agentic(&connection, &self.id).await? {
            return Err(HouseholdError::Forbidden(NOT_AGENTIC.into()));
        }
        Ok(connection)
    }

    pub(crate) async fn log(
        &self,
        connection: &Connection,
        actor: &Actor,
        post: Option<&StoredMessage>,
        what: &str,
    ) -> HouseholdResult<()> {
        write_log_entry(
            connection,
            LogEntry {
                household_id: &self.id,
                post_id: post.map(|post| post.id.as_str()),
                post_title: post.and_then(|post| post.title.as_deref()),
                who: &author_of(actor),
                what,
                at: self.clock.now(),
            },
        )
        .await
    }

    pub(super) async fn refuse<T>(
        &self,
        connection: &Connection,
        actor: &Actor,
        refusal: Refusal<'_>,
        error: fn(String) -> HouseholdError,
    ) -> HouseholdResult<T> {
        self.log(connection, actor, refusal.post, refusal.what)
            .await?;
        Err(error(refusal.message))
    }

    pub(super) async fn checked_text(
        &self,
        connection: &Connection,
        actor: &Actor,
        post: Option<&StoredMessage>,
        texts: &[&str],
    ) -> HouseholdResult<()> {
        if texts
            .iter()
            .any(|text| text.chars().count() > LONGEST_MESSAGE)
        {
            return Err(HouseholdError::Invalid(
                "Keep it under 4,000 characters.".into(),
            ));
        }
        if texts.iter().any(|text| looks_like_a_secret(text)) {
            let refusal = Refusal {
                post,
                what: "was refused: the text looked like a password or key, so it was not stored",
                message: LOOKS_LIKE_A_SECRET.into(),
            };
            return self
                .refuse(connection, actor, refusal, HouseholdError::Invalid)
                .await;
        }
        Ok(())
    }

    pub(crate) async fn thread_with_id(
        &self,
        connection: &Connection,
        post_id: &str,
    ) -> HouseholdResult<StoredMessage> {
        let message = message_with_id(connection, &self.id, post_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That message".into()))?;
        match &message.reply_to {
            Some(thread_id) => Box::pin(self.thread_with_id(connection, thread_id)).await,
            None => Ok(message),
        }
    }

    pub async fn post_message(
        &self,
        actor: &Actor,
        draft: MessageDraft,
    ) -> HouseholdResult<PostedMessage> {
        drop(self.agentic_connection().await?);
        if draft.agents_run_on == Some(AgentsRunOn::ApiKey) {
            self.ask_first(actor, &starting_a_paid_thread(draft.title.trim()))
                .await?;
        }
        let connection = self.agentic_connection().await?;
        self.forget_old_messages(&connection).await?;
        let title = draft.title.trim();
        let in_scope = draft
            .in_scope
            .as_deref()
            .map(str::trim)
            .filter(|scope| !scope.is_empty());
        let out_of_scope = draft.out_of_scope.as_deref().map(str::trim);
        let texts = [
            title,
            draft.text.as_str(),
            in_scope.unwrap_or_default(),
            out_of_scope.unwrap_or_default(),
        ];
        self.checked_text(&connection, actor, None, &texts).await?;
        check_shape(title, &draft.text, draft.is_task, in_scope)?;
        let needs_ok = draft.is_task && (draft.needs_ok || touches_something_risky(&texts));
        let author = author_of(actor);
        let id = insert_message(
            &connection,
            NewMessage {
                household_id: &self.id,
                reply_to: None,
                author: &author,
                title: Some(title),
                text: draft.text.trim(),
                in_scope,
                out_of_scope,
                is_task: draft.is_task,
                needs_ok,
                posted_at: self.clock.now(),
            },
        )
        .await?;
        self.save_runs_on(&connection, &id, draft.agents_run_on)
            .await?;
        let posted = self.thread_with_id(&connection, &id).await?;
        let what = match (draft.is_task, needs_ok) {
            (true, true) => "posted it, needing a person's OK",
            (true, false) => "posted it as a task",
            _ => "posted it",
        };
        self.log(&connection, actor, Some(&posted), what).await?;
        let everything_written = format!("{title}\n{}", draft.text);
        let written = Written {
            thread: &posted,
            writer: &author,
            text: &everything_written,
            starts_the_thread: true,
        };
        self.wake_agents(&connection, written).await?;
        drop(connection);
        if needs_ok {
            let ask = format!("OK needed in Agentic Messaging: {title}");
            self.ping_to_ask(&actor.member, &actor.member.id, &ask)
                .await?;
        }
        Ok(PostedMessage { id })
    }

    pub async fn reply_to_message(
        &self,
        actor: &Actor,
        post_id: &str,
        text: &str,
    ) -> HouseholdResult<PostedMessage> {
        let connection = self.agentic_connection().await?;
        let thread = self.thread_with_id(&connection, post_id).await?;
        let id = self.add_reply(&connection, actor, &thread, text).await?;
        self.log(&connection, actor, Some(&thread), "replied")
            .await?;
        Ok(PostedMessage { id })
    }

    pub(super) async fn add_reply(
        &self,
        connection: &Connection,
        actor: &Actor,
        thread: &StoredMessage,
        text: &str,
    ) -> HouseholdResult<String> {
        self.checked_text(connection, actor, Some(thread), &[text])
            .await?;
        if text.trim().is_empty() {
            return Err(HouseholdError::Invalid("Write something to reply.".into()));
        }
        if reply_count(connection, &thread.id).await? >= MOST_REPLIES {
            return Err(HouseholdError::TooMany(TOO_MANY_REPLIES.into()));
        }
        let author = author_of(actor);
        let id = insert_message(
            connection,
            NewMessage {
                household_id: &self.id,
                reply_to: Some(&thread.id),
                author: &author,
                title: None,
                text: text.trim(),
                in_scope: None,
                out_of_scope: None,
                is_task: false,
                needs_ok: false,
                posted_at: self.clock.now(),
            },
        )
        .await?;
        let written = Written {
            thread,
            writer: &author,
            text,
            starts_the_thread: false,
        };
        self.wake_agents(connection, written).await?;
        Ok(id)
    }
}

fn check_shape(
    title: &str,
    text: &str,
    is_task: bool,
    in_scope: Option<&str>,
) -> HouseholdResult<()> {
    if title.is_empty() {
        return Err(HouseholdError::Invalid(NEEDS_A_TITLE.into()));
    }
    if title.chars().count() > LONGEST_TITLE {
        return Err(HouseholdError::Invalid(
            "Keep the title under 120 characters.".into(),
        ));
    }
    if text.trim().is_empty() {
        return Err(HouseholdError::Invalid("Write the message.".into()));
    }
    if is_task && in_scope.is_none() {
        return Err(HouseholdError::Invalid(NEEDS_SCOPE.into()));
    }
    Ok(())
}
