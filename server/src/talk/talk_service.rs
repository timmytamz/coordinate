use chrono::Duration;

use super::chat_store::{
    add_line, chat_summary, chats_of, forget_chats, forget_chats_before, lines_of, start_chat,
};
use super::conversation::{opening_message, system_prompt};
use super::link_service::require_the_person;
use super::model::{
    ChangeLine, Chat, ChatLine, ChatSummary, SaidDraft, Speaker, TalkReply, WaitingChange,
    WhoCanTap,
};
use super::providers::ai_name;
use super::tool_loop::{TurnPlan, run_turn};
use super::waiting_store::{drop_waiting_change, save_waiting_change, waiting_change};
use crate::activity::model::ActivityEntry;
use crate::coordinate::Coordinate;
use crate::mcp::agent_context::AgentContext;
use crate::mcp::session::logged_outcome;
use crate::members::access::HouseholdAccess;
use crate::members::model::{Access, Actor};
use crate::platform::errors::{HouseholdError, HouseholdResult};

const LONGEST_SAID: usize = 4000;
const LONGEST_TITLE: usize = 55;
const DAYS_CHATS_ARE_KEPT: i64 = 30;
const HOURS_A_CHANGE_WAITS: i64 = 24;
const TALK_NETWORK: &str = "talk";

pub fn chat_title(said: &str) -> String {
    if said.chars().count() <= LONGEST_TITLE {
        return said.to_string();
    }
    let mut title = String::new();
    for word in said.split_whitespace() {
        let longer = if title.is_empty() {
            word.to_string()
        } else {
            format!("{title} {word}")
        };
        if longer.chars().count() > LONGEST_TITLE {
            break;
        }
        title = longer;
    }
    format!("{title}…")
}

fn cleaned_said(text: &str) -> HouseholdResult<String> {
    let said = text.trim();
    if said.is_empty() {
        return Err(HouseholdError::Invalid(
            "Say or type something first.".into(),
        ));
    }
    if said.chars().count() > LONGEST_SAID {
        return Err(HouseholdError::Invalid(
            "That's too long. Keep it under 4,000 characters.".into(),
        ));
    }
    Ok(said.to_string())
}

fn change_lines(entries: Vec<ActivityEntry>) -> Vec<ChangeLine> {
    entries
        .into_iter()
        .map(|entry| ChangeLine {
            activity_id: entry.id,
            summary: entry.summary,
        })
        .collect()
}

fn acting_through(actor: &Actor, ai_name: &str) -> Actor {
    Actor {
        member: actor.member.clone(),
        agent: Some(ai_name.to_string()),
        access: Access::Agent,
    }
}

impl Coordinate {
    fn talk_context(&self, access: &HouseholdAccess, ai_name: &str) -> AgentContext {
        AgentContext {
            coordinate: self.clone(),
            household: access.household.clone(),
            actor: acting_through(&access.actor, ai_name),
            network: TALK_NETWORK.into(),
        }
    }

    async fn earlier_lines(
        &self,
        member_id: &str,
        chat_id: Option<&str>,
    ) -> HouseholdResult<Vec<(Speaker, String)>> {
        let Some(chat_id) = chat_id else {
            return Ok(Vec::new());
        };
        let connection = self.database.lock().await;
        chat_summary(&connection, member_id, chat_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That chat".into()))?;
        let lines = lines_of(&connection, chat_id).await?;
        Ok(lines
            .into_iter()
            .map(|line| (line.speaker, line.text))
            .collect())
    }

    pub async fn say(
        &self,
        access: &HouseholdAccess,
        draft: SaidDraft,
    ) -> HouseholdResult<TalkReply> {
        require_the_person(&access.actor)?;
        let said = cleaned_said(&draft.text)?;
        let member_id = access.actor.member.id.clone();
        let connection = self.ai_connection(&member_id).await?;
        let now = self.clock.now();
        forget_chats_before(
            &*self.database.lock().await,
            now - Duration::days(DAYS_CHATS_ARE_KEPT),
        )
        .await?;
        let earlier = self
            .earlier_lines(&member_id, draft.chat_id.as_deref())
            .await?;
        let name = ai_name(connection.provider, &connection.model);
        let context = self.talk_context(access, &name);
        let position = access.household.activity_position().await?;
        let outcome = run_turn(TurnPlan {
            transport: &*self.ai,
            connection: &connection,
            context: &context,
            system: system_prompt(&access.actor.member.name, &now.date().to_string()),
            opening: opening_message(&earlier, &said),
            who_can_tap: WhoCanTap::ThePersonTalking,
            stop_by: None,
        })
        .await?;
        let changes = change_lines(
            access
                .household
                .changes_since(&context.actor, position)
                .await?,
        );
        let waiting_change = match outcome.waiting_call {
            Some(waiting) => Some(WaitingChange {
                question: waiting.question,
                id: save_waiting_change(
                    &*self.database.lock().await,
                    &member_id,
                    &waiting.call,
                    &name,
                    now,
                )
                .await?,
            }),
            None => None,
        };
        let person_line = ChatLine {
            speaker: Speaker::Person,
            text: said.clone(),
            said_at: now,
            changes: Vec::new(),
            waiting_change: None,
        };
        let reply = ChatLine {
            speaker: Speaker::Ai,
            text: outcome.text,
            said_at: now,
            changes,
            waiting_change,
        };
        let database = self.database.lock().await;
        let chat_id = match draft.chat_id {
            Some(chat_id) => chat_id,
            None => start_chat(&database, &member_id, &chat_title(&said), now).await?,
        };
        add_line(&database, &chat_id, &person_line).await?;
        add_line(&database, &chat_id, &reply).await?;
        Ok(TalkReply { chat_id, reply })
    }

    pub async fn my_chats(&self, access: &HouseholdAccess) -> HouseholdResult<Vec<ChatSummary>> {
        require_the_person(&access.actor)?;
        chats_of(&*self.database.lock().await, &access.actor.member.id).await
    }

    pub async fn my_chat(&self, access: &HouseholdAccess, chat_id: &str) -> HouseholdResult<Chat> {
        require_the_person(&access.actor)?;
        let connection = self.database.lock().await;
        let summary = chat_summary(&connection, &access.actor.member.id, chat_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That chat".into()))?;
        Ok(Chat {
            id: summary.id,
            title: summary.title,
            lines: lines_of(&connection, chat_id).await?,
        })
    }

    pub async fn forget_my_chats(&self, access: &HouseholdAccess) -> HouseholdResult<()> {
        require_the_person(&access.actor)?;
        forget_chats(&*self.database.lock().await, &access.actor.member.id).await
    }

    pub async fn answer_waiting_change(
        &self,
        access: &HouseholdAccess,
        waiting_id: &str,
        is_yes: bool,
    ) -> HouseholdResult<Vec<ChangeLine>> {
        require_the_person(&access.actor)?;
        let member_id = &access.actor.member.id;
        let oldest_kept = self.clock.now() - Duration::hours(HOURS_A_CHANGE_WAITS);
        let waiting = waiting_change(
            &*self.database.lock().await,
            member_id,
            waiting_id,
            oldest_kept,
        )
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That change".into()))?;
        if is_yes {
            let context = self.talk_context(access, &waiting.ai_name);
            let position = access.household.activity_position().await?;
            logged_outcome(&context, &waiting.call.name, waiting.call.arguments).await?;
            drop_waiting_change(&*self.database.lock().await, member_id, waiting_id).await?;
            return Ok(change_lines(
                access
                    .household
                    .changes_since(&context.actor, position)
                    .await?,
            ));
        }
        drop_waiting_change(&*self.database.lock().await, member_id, waiting_id).await?;
        Ok(Vec::new())
    }
}
