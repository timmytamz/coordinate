use super::model::{PostedMessage, Question};
use super::store::{ask, stop_waiting};
use crate::household::Household;
use crate::households::management::require_dashboard;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const NOT_WAITING_ON_YOU: &str = "That thread isn't waiting on you.";

impl Household {
    pub async fn ask_person(
        &self,
        actor: &Actor,
        question: Question,
    ) -> HouseholdResult<PostedMessage> {
        let person = self.member_named(&question.person).await?;
        let thread = {
            let connection = self.agentic_connection().await?;
            let thread = self.thread_with_id(&connection, &question.post_id).await?;
            self.checked_text(&connection, actor, Some(&thread), &[&question.question])
                .await?;
            let asked = question.question.trim();
            if asked.is_empty() {
                return Err(HouseholdError::Invalid(
                    "Write the question or the step you need.".into(),
                ));
            }
            ask(&connection, &thread.id, &person.id, asked, self.clock.now()).await?;
            let what = format!("asked {} to step in: {asked}", person.name);
            self.log(&connection, actor, Some(&thread), &what).await?;
            thread
        };
        let title = thread.title.clone().unwrap_or_default();
        self.ping_to_ask(
            &actor.member,
            &person.id,
            &format!("{title}: {}", question.question.trim()),
        )
        .await?;
        Ok(PostedMessage { id: thread.id })
    }

    pub async fn answer_question(
        &self,
        actor: &Actor,
        post_id: &str,
        text: &str,
    ) -> HouseholdResult<PostedMessage> {
        require_dashboard(actor)?;
        let connection = self.agentic_connection().await?;
        let thread = self.thread_with_id(&connection, post_id).await?;
        let is_waiting_on_me = thread
            .waiting_on
            .as_ref()
            .is_some_and(|waiting| waiting.member_id == actor.member.id);
        if !is_waiting_on_me {
            return Err(HouseholdError::Conflict(NOT_WAITING_ON_YOU.into()));
        }
        let id = self.add_reply(&connection, actor, &thread, text).await?;
        stop_waiting(&connection, &thread.id).await?;
        self.log(
            &connection,
            actor,
            Some(&thread),
            "answered, so the agents can carry on",
        )
        .await?;
        Ok(PostedMessage { id })
    }
}
