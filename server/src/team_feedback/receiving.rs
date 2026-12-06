use chrono::Duration;

use super::board_store::ask_for_board;
use super::store::{
    ArrivingFeedback, arrivals_from_everyone_since, arrivals_since, delete_with_removal_key,
    forget_before, insert_shared_feedback, note_arrival,
};
use crate::accounts::rules::tidy_email;
use crate::coordinate::Coordinate;
use crate::feedback::message::cleaned_feedback;
use crate::feedback::team_delivery::{TeamReceipt, TeamSubmission};
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::{new_id, new_secret};
use crate::platform::secrets::fingerprint;

const DAILY_LIMIT_PER_SENDER: i64 = 20;
const DAILY_LIMIT_FOR_EVERYONE: i64 = 2000;
const DAYS_ARRIVALS_ARE_KEPT: i64 = 2;
const DAYS_SHARED_FEEDBACK_IS_KEPT: i64 = 730;
const LONGEST_APP_VERSION: usize = 40;
const SENDER_SIGNING_PREFIX: &str = "team-feedback-sender:";
const TOO_MANY: &str = "Lots of feedback has arrived from here today. Please try again tomorrow.";

fn tidy_app_version(version: &str) -> String {
    version
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || ".-+".contains(*character))
        .take(LONGEST_APP_VERSION)
        .collect()
}

impl Coordinate {
    pub fn is_team_inbox_open(&self) -> bool {
        self.team_inbox_admins.is_inbox_open()
    }

    pub(super) fn team_inbox_must_be_open(&self) -> HouseholdResult<()> {
        if self.is_team_inbox_open() {
            Ok(())
        } else {
            Err(HouseholdError::NotFound("The team feedback inbox".into()))
        }
    }

    pub async fn receive_team_feedback(
        &self,
        network: &str,
        submission: TeamSubmission,
    ) -> HouseholdResult<TeamReceipt> {
        self.team_inbox_must_be_open()?;
        let message = cleaned_feedback(&submission.message)?;
        let reply_email = submission
            .reply_email
            .as_deref()
            .map(tidy_email)
            .transpose()?;
        let sender = self
            .secret
            .sign(&format!("{SENDER_SIGNING_PREFIX}{network}"));
        let now = self.clock.now();
        let connection = self.database.lock().await;
        forget_before(
            &connection,
            now - Duration::days(DAYS_ARRIVALS_ARE_KEPT),
            now - Duration::days(DAYS_SHARED_FEEDBACK_IS_KEPT),
        )
        .await?;
        let a_day_ago = now - Duration::days(1);
        if arrivals_since(&connection, &sender, a_day_ago).await? >= DAILY_LIMIT_PER_SENDER
            || arrivals_from_everyone_since(&connection, a_day_ago).await?
                >= DAILY_LIMIT_FOR_EVERYONE
        {
            return Err(HouseholdError::TooMany(TOO_MANY.into()));
        }
        let receipt = TeamReceipt {
            id: new_id(),
            removal_key: new_secret(),
        };
        let removal_key_hash = fingerprint(&receipt.removal_key);
        let arriving = ArrivingFeedback {
            id: &receipt.id,
            kind: submission.kind,
            message: &message,
            reply_email: reply_email.as_deref(),
            app_version: &tidy_app_version(&submission.app_version),
            received_at: now,
            removal_key_hash: &removal_key_hash,
        };
        insert_shared_feedback(&connection, arriving).await?;
        if submission.show_on_board {
            ask_for_board(&connection, &receipt.id).await?;
        }
        note_arrival(&connection, &sender, now).await?;
        Ok(receipt)
    }

    pub async fn withdraw_team_feedback(&self, id: &str, removal_key: &str) -> HouseholdResult<()> {
        self.team_inbox_must_be_open()?;
        let removed =
            delete_with_removal_key(&*self.database.lock().await, id, &fingerprint(removal_key))
                .await?;
        if removed == 0 {
            return Err(HouseholdError::NotFound("That shared feedback".into()));
        }
        Ok(())
    }
}
