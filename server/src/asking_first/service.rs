use chrono::Duration;

use super::model::{Answer, AskKey, AskState, AskView, AsksView, BigAction, NewAsk, StoredAsk};
use super::rules::{
    KEPT_FOR_DAYS, MOST_WAITING_PER_PERSON, WAITS_FOR_HOURS, allowed_since, no_still_stands,
    state_of, view_of, waiting_since,
};
use super::store::{
    answer_waiting_ask, ask_of, asks_of, forget_old_asks, newest_ask_like, save_ask,
    take_back_unused, use_allowed_ask, waiting_count,
};
use crate::household::Household;
use crate::households::management::require_dashboard;
use crate::members::model::{Access, Actor};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::secrets::fingerprint;

const ALREADY_ANSWERED: &str = "That was already answered, or it ran out. Nothing was changed.";
const ALREADY_DONE: &str = "Your AI already did it, so it's too late to take back.";

fn waiting_words(person: &str, to_do: &str) -> String {
    format!(
        "{person} has to allow this in Coordinate first. Ask {person} to open Coordinate and tap Allow once on the card that says your AI wants to {to_do}. Then call this tool again with the same details. The ask runs out in {WAITS_FOR_HOURS} hours."
    )
}

fn still_waiting_words(person: &str) -> String {
    format!("Still waiting for {person} to answer in Coordinate. Nothing was changed.")
}

fn said_no_words(person: &str) -> String {
    format!("{person} said no. Don't ask again unless {person} tells you to.")
}

fn too_many_waiting_words(person: &str) -> String {
    format!(
        "{MOST_WAITING_PER_PERSON} things are already waiting for {person} to answer in Coordinate. Ask {person} to answer those first."
    )
}

fn waiting(words: String) -> HouseholdError {
    HouseholdError::Forbidden(words)
}

impl Household {
    pub async fn ask_first(&self, actor: &Actor, action: &BigAction) -> HouseholdResult<()> {
        if actor.access == Access::Dashboard {
            return Ok(());
        }
        let person = &actor.member.name;
        let now = self.clock.now();
        let details_fingerprint = fingerprint(&action.details);
        let key = AskKey {
            household_id: &self.id,
            member_id: &actor.member.id,
            kind: &action.kind,
            details_fingerprint: &details_fingerprint,
        };
        {
            let connection = self.database.lock().await;
            if let Some(ask) = newest_ask_like(&connection, &key).await? {
                match state_of(&ask, now) {
                    AskState::Waiting => return Err(waiting(still_waiting_words(person))),
                    AskState::Allowed
                        if use_allowed_ask(&connection, &ask.id, now, allowed_since(now))
                            .await? =>
                    {
                        return Ok(());
                    }
                    _ if no_still_stands(&ask, now) => {
                        return Err(waiting(said_no_words(person)));
                    }
                    _ => {}
                }
            }
            let already_waiting =
                waiting_count(&connection, &self.id, &actor.member.id, waiting_since(now)).await?;
            if already_waiting >= MOST_WAITING_PER_PERSON {
                return Err(HouseholdError::TooMany(too_many_waiting_words(person)));
            }
            forget_old_asks(&connection, &self.id, now - Duration::days(KEPT_FOR_DAYS)).await?;
            save_ask(
                &connection,
                NewAsk {
                    id: &new_id(),
                    household_id: &self.id,
                    member_id: &actor.member.id,
                    agent: actor.agent.as_deref(),
                    action,
                    details_fingerprint: &details_fingerprint,
                    asked_at: now,
                },
            )
            .await?;
        }
        let ping = format!(
            "Your AI wants to {}. Open Coordinate to allow it or not.",
            action.to_do
        );
        self.ping_to_ask(&actor.member, &actor.member.id, &ping)
            .await?;
        Err(waiting(waiting_words(person, &action.to_do)))
    }

    pub async fn asks(&self, actor: &Actor) -> HouseholdResult<AsksView> {
        let now = self.clock.now();
        let asks = asks_of(
            &*self.database.lock().await,
            &self.id,
            &actor.member.id,
            now - Duration::days(KEPT_FOR_DAYS),
        )
        .await?;
        Ok(AsksView {
            asks: asks.into_iter().map(|ask| view_of(ask, now)).collect(),
        })
    }

    pub async fn answer_ask(
        &self,
        actor: &Actor,
        ask_id: &str,
        answer: Answer,
    ) -> HouseholdResult<AskView> {
        require_dashboard(actor)?;
        let now = self.clock.now();
        let connection = self.database.lock().await;
        self.own_ask(&connection, actor, ask_id).await?;
        let is_saved = match answer {
            Answer::TakenBack => take_back_unused(&connection, ask_id, now).await?,
            Answer::Allowed | Answer::SaidNo => {
                answer_waiting_ask(&connection, ask_id, answer, now, waiting_since(now)).await?
            }
        };
        if !is_saved {
            let words = if answer == Answer::TakenBack {
                ALREADY_DONE
            } else {
                ALREADY_ANSWERED
            };
            return Err(HouseholdError::Conflict(words.into()));
        }
        Ok(view_of(
            self.own_ask(&connection, actor, ask_id).await?,
            now,
        ))
    }

    async fn own_ask(
        &self,
        connection: &libsql::Connection,
        actor: &Actor,
        ask_id: &str,
    ) -> HouseholdResult<StoredAsk> {
        ask_of(connection, &self.id, &actor.member.id, ask_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That ask".into()))
    }
}
