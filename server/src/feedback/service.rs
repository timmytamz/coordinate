use chrono::Duration;

use super::message::cleaned_feedback;
use super::model::{FeedbackDraft, SentFeedback};
use super::sharing::reply_email_for_sharing;
use super::sharing_store::sharing_of;
use super::store::{
    StoredFeedback, delete_feedback, feedback_from, insert_feedback, one_feedback, sent_since,
};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};

const DAILY_FEEDBACK_LIMIT: i64 = 20;
const TEAM_COPY_KEPT: &str = "Couldn't reach the Coordinate team to delete their copy, so it's kept here too. Try again later.";

impl Household {
    pub async fn send_feedback(
        &self,
        actor: &Actor,
        draft: FeedbackDraft,
    ) -> HouseholdResult<SentFeedback> {
        let message = cleaned_feedback(&draft.message)?;
        let reply_email =
            reply_email_for_sharing(draft.share_with_team, draft.reply_email.clone())?;
        let feedback_id = self.save_feedback(actor, &draft, &message).await?;
        if draft.share_with_team {
            self.deliver_to_team(&feedback_id, draft.kind, &message, reply_email)
                .await?;
        }
        self.my_one_feedback(actor, &feedback_id).await
    }

    async fn save_feedback(
        &self,
        actor: &Actor,
        draft: &FeedbackDraft,
        message: &str,
    ) -> HouseholdResult<String> {
        let now = self.clock.now();
        let connection = self.database.lock().await;
        let sent_today = sent_since(&connection, &actor.member.id, now - Duration::days(1)).await?;
        if sent_today >= DAILY_FEEDBACK_LIMIT {
            return Err(HouseholdError::TooMany(
                "You've sent 20 pieces of feedback today. Please try again tomorrow.".into(),
            ));
        }
        let feedback = StoredFeedback {
            member_id: &actor.member.id,
            kind: draft.kind,
            message,
            sent_at: now,
        };
        insert_feedback(&connection, feedback).await
    }

    pub async fn my_feedback(&self, actor: &Actor) -> HouseholdResult<Vec<SentFeedback>> {
        feedback_from(&*self.database.lock().await, &actor.member.id).await
    }

    pub(crate) async fn my_one_feedback(
        &self,
        actor: &Actor,
        feedback_id: &str,
    ) -> HouseholdResult<SentFeedback> {
        one_feedback(&*self.database.lock().await, &actor.member.id, feedback_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That feedback".into()))
    }

    pub async fn delete_my_feedback(
        &self,
        actor: &Actor,
        feedback_id: &str,
    ) -> HouseholdResult<()> {
        let sharing = sharing_of(&*self.database.lock().await, &actor.member.id, feedback_id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That feedback".into()))?;
        if let Some(receipt) = &sharing.receipt {
            let address = sharing
                .team_address
                .as_deref()
                .unwrap_or(&self.team_delivery.address);
            self.team_delivery
                .transport
                .withdraw(address, receipt)
                .await
                .map_err(|_| HouseholdError::Unavailable(TEAM_COPY_KEPT.into()))?;
        }
        let deleted =
            delete_feedback(&*self.database.lock().await, &actor.member.id, feedback_id).await?;
        if deleted == 0 {
            return Err(HouseholdError::NotFound("That feedback".into()));
        }
        Ok(())
    }
}
