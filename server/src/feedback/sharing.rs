use super::model::{FeedbackKind, SentFeedback, SharingRequest, TeamSharing};
use super::sharing_store::{TeamCopy, mark_sent, mark_unreached, sharing_of};
use super::team_delivery::TeamSubmission;
use crate::accounts::rules::tidy_email;
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const EMAIL_ONLY_WHEN_SHARING: &str =
    "Add a reply email only when you also send this to the Coordinate team.";
const EMAIL_LOOKS_WRONG: &str = "That email doesn't look right. Fix it, or leave the box empty.";

fn tidy_reply_email(email: Option<String>) -> HouseholdResult<Option<String>> {
    let Some(email) = email.filter(|email| !email.trim().is_empty()) else {
        return Ok(None);
    };
    tidy_email(&email)
        .map(Some)
        .map_err(|_| HouseholdError::Invalid(EMAIL_LOOKS_WRONG.into()))
}

pub fn reply_email_for_sharing(
    share_with_team: bool,
    email: Option<String>,
) -> HouseholdResult<Option<String>> {
    let reply_email = tidy_reply_email(email)?;
    if reply_email.is_some() && !share_with_team {
        return invalid(EMAIL_ONLY_WHEN_SHARING);
    }
    Ok(reply_email)
}

impl Household {
    pub async fn share_my_feedback(
        &self,
        actor: &Actor,
        feedback_id: &str,
        request: SharingRequest,
    ) -> HouseholdResult<SentFeedback> {
        let typed_email = tidy_reply_email(request.reply_email)?;
        let feedback = self.my_one_feedback(actor, feedback_id).await?;
        if feedback.team_sharing == TeamSharing::SentToTeam {
            return Ok(feedback);
        }
        let earlier_email = sharing_of(&*self.database.lock().await, &actor.member.id, feedback_id)
            .await?
            .and_then(|sharing| sharing.reply_email);
        self.deliver_to_team(
            feedback_id,
            feedback.kind,
            &feedback.message,
            typed_email.or(earlier_email),
        )
        .await?;
        self.my_one_feedback(actor, feedback_id).await
    }

    pub(crate) async fn deliver_to_team(
        &self,
        feedback_id: &str,
        kind: FeedbackKind,
        message: &str,
        reply_email: Option<String>,
    ) -> HouseholdResult<()> {
        let submission = TeamSubmission {
            kind,
            message: message.to_string(),
            reply_email,
            app_version: APP_VERSION.to_string(),
        };
        let delivery = &self.team_delivery;
        let delivered = delivery
            .transport
            .deliver(&delivery.address, &submission)
            .await;
        let connection = self.database.lock().await;
        match delivered {
            Ok(receipt) => {
                let copy = TeamCopy {
                    receipt,
                    team_address: delivery.address.clone(),
                };
                mark_sent(&connection, feedback_id, &copy).await
            }
            Err(_) => {
                mark_unreached(&connection, feedback_id, submission.reply_email.as_deref()).await
            }
        }
    }
}
