use super::model::{
    PaysWith, SeatChange, SeatDraft, SeatName, SeatView, SeatsOverview, StoredSeat,
};
use super::prices::{
    agent_name, default_model, in_micro_dollars, in_us_dollars, model_choices, provider_for,
};
use super::rules::{
    MOST_AGENT_REPLIES_IN_A_ROW, STARTING_DAILY_LIMIT_US_DOLLARS, checked_limit, checked_model,
    is_only_a_pause, may_change,
};
use super::store::{forget_seat, save_seat, seat_named, seats_in, spending_on};
use crate::coordinate::Coordinate;
use crate::household::Household;
use crate::members::access::HouseholdAccess;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::talk::key_lock::{open_key, seal_key};
use crate::talk::link_service::{cleaned_pasted_key, require_the_person};
use crate::talk::link_store::link_of;
use crate::talk::model::{AiConnection, AiProvider};

const NOT_AGENTIC: &str = "Agents that Coordinate runs only work in an agentic household.";
const WRONG_KEY: &str =
    "Claude needs an Anthropic or OpenRouter key, and Grok an xAI or OpenRouter key.";
const NO_TALK_LINK: &str = "Link OpenRouter in Talk first, or paste an OpenRouter key here.";

pub fn key_lock_label(household_id: &str, seat: SeatName) -> String {
    format!("agent seat {household_id} {}", agent_name(seat))
}

impl Coordinate {
    async fn require_agentic(&self, access: &HouseholdAccess) -> HouseholdResult<()> {
        if !access.household.is_agentic().await? {
            return Err(HouseholdError::Forbidden(NOT_AGENTIC.into()));
        }
        Ok(())
    }

    pub async fn agent_seats(&self, access: &HouseholdAccess) -> HouseholdResult<SeatsOverview> {
        self.require_agentic(access).await?;
        access.household.agent_seat_overview(&access.actor).await
    }

    async fn key_for(&self, actor: &Actor, draft: &SeatDraft) -> HouseholdResult<String> {
        if draft.pays_with != PaysWith::TalkOpenrouter {
            return cleaned_pasted_key(draft.key.as_deref(), true);
        }
        let link = link_of(&*self.database.lock().await, &actor.member.id)
            .await?
            .filter(|link| link.provider == AiProvider::Openrouter)
            .ok_or_else(|| HouseholdError::Invalid(NO_TALK_LINK.into()))?;
        open_key(&self.secret, &actor.member.id, &link.sealed_key)
            .ok_or_else(|| HouseholdError::Invalid(NO_TALK_LINK.into()))
    }

    pub async fn add_agent_seat(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
        draft: SeatDraft,
    ) -> HouseholdResult<SeatsOverview> {
        require_the_person(&access.actor)?;
        self.require_agentic(access).await?;
        let household_id = &access.household.id;
        if let Some(existing) = seat_named(&*self.database.lock().await, household_id, seat).await?
        {
            may_change(&access.actor, &existing)?;
        }
        let provider = provider_for(seat, draft.pays_with)
            .ok_or_else(|| HouseholdError::Invalid(WRONG_KEY.into()))?;
        let model = match draft.model.as_deref() {
            Some(model) => checked_model(model)?,
            None => default_model(seat, provider),
        };
        let limit = checked_limit(
            draft
                .daily_limit_us_dollars
                .unwrap_or(STARTING_DAILY_LIMIT_US_DOLLARS),
        )?;
        let key = self.key_for(&access.actor, &draft).await?;
        let connection = AiConnection {
            provider,
            model,
            key,
            address: None,
        };
        self.check_ai_answers(&connection).await?;
        let stored = StoredSeat {
            household_id: household_id.clone(),
            seat,
            member_id: access.actor.member.id.clone(),
            member_name: access.actor.member.name.clone(),
            provider,
            sealed_key: seal_key(
                &self.secret,
                &key_lock_label(household_id, seat),
                &connection.key,
            ),
            model: connection.model,
            daily_limit_micro_dollars: in_micro_dollars(limit),
            is_paused: false,
            key_stopped_working: false,
            added_at: self.clock.now(),
        };
        save_seat(&*self.database.lock().await, &stored).await?;
        self.agent_seats(access).await
    }

    pub(crate) async fn seat_for_change(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
    ) -> HouseholdResult<StoredSeat> {
        self.require_agentic(access).await?;
        seat_named(&*self.database.lock().await, &access.household.id, seat)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That agent".into()))
    }

    pub async fn change_agent_seat(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
        change: SeatChange,
    ) -> HouseholdResult<SeatsOverview> {
        let mut stored = self.seat_for_change(access, seat).await?;
        if !is_only_a_pause(&change) {
            require_the_person(&access.actor)?;
            may_change(&access.actor, &stored)?;
        }
        if let Some(model) = change.model.as_deref() {
            stored.model = checked_model(model)?;
        }
        if let Some(limit) = change.daily_limit_us_dollars {
            stored.daily_limit_micro_dollars = in_micro_dollars(checked_limit(limit)?);
        }
        if let Some(is_paused) = change.is_paused {
            stored.is_paused = is_paused;
        }
        save_seat(&*self.database.lock().await, &stored).await?;
        self.agent_seats(access).await
    }

    pub async fn remove_agent_seat(
        &self,
        access: &HouseholdAccess,
        seat: SeatName,
    ) -> HouseholdResult<()> {
        require_the_person(&access.actor)?;
        let stored = self.seat_for_change(access, seat).await?;
        may_change(&access.actor, &stored)?;
        forget_seat(&*self.database.lock().await, &access.household.id, seat).await
    }
}

impl Household {
    pub async fn agent_seat_overview(&self, actor: &Actor) -> HouseholdResult<SeatsOverview> {
        let connection = self.database.lock().await;
        let today = self.clock.now().date();
        let mut seats = Vec::new();
        for seat in seats_in(&connection, &self.id).await? {
            let spending = spending_on(&connection, &seat.household_id, seat.seat, today).await?;
            seats.push(SeatView {
                name: seat.seat,
                agent: agent_name(seat.seat),
                is_yours: seat.member_id == actor.member.id,
                key_owner: seat.member_name,
                pays_with: seat.provider,
                model: seat.model,
                daily_limit_us_dollars: in_us_dollars(seat.daily_limit_micro_dollars),
                spent_today_us_dollars: in_us_dollars(spending.spent_micro_dollars),
                replies_today: spending.replies,
                limit_reached: spending.spent_micro_dollars >= seat.daily_limit_micro_dollars,
                is_paused: seat.is_paused,
                key_stopped_working: seat.key_stopped_working,
                added_at: seat.added_at,
            });
        }
        let talk_link = link_of(&connection, &actor.member.id).await?;
        drop(connection);
        Ok(SeatsOverview {
            subscriptions: self.plan_views(actor).await?,
            spent_today_us_dollars: seats.iter().map(|seat| seat.spent_today_us_dollars).sum(),
            daily_limit_us_dollars: seats.iter().map(|seat| seat.daily_limit_us_dollars).sum(),
            seats,
            most_agent_replies_in_a_row: MOST_AGENT_REPLIES_IN_A_ROW,
            model_choices: model_choices(),
            can_use_talk_openrouter: talk_link
                .is_some_and(|link| link.provider == AiProvider::Openrouter),
        })
    }

    pub async fn pause_agent_seat(
        &self,
        actor: &Actor,
        seat: SeatName,
    ) -> HouseholdResult<SeatsOverview> {
        let connection = self.database.lock().await;
        let mut stored = seat_named(&connection, &self.id, seat)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That agent".into()))?;
        stored.is_paused = true;
        save_seat(&connection, &stored).await?;
        drop(connection);
        self.agent_seat_overview(actor).await
    }
}
