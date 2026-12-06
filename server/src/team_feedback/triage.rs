use super::board_store::set_on_board;
use super::model::{
    BoardFilter, InboxFilter, KindCounts, SharedFeedback, StatusCounts, TagCount, TeamInbox,
    TeamInboxSummary, TriageChanges, TriageStatus,
};
use super::rules::{statuses_in, tidy_search, tidy_tag, tidy_tags};
use super::store::{every_shared_feedback, one_shared_feedback, save_triage};
use crate::accounts::store::account_with_id;
use crate::coordinate::Coordinate;
use crate::feedback::model::FeedbackKind;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};

fn not_found() -> HouseholdError {
    HouseholdError::NotFound("The team feedback inbox".into())
}

fn matches(feedback: &SharedFeedback, filter: &InboxFilter, search: Option<&str>) -> bool {
    let tag = filter.tag.as_deref().map(tidy_tag);
    statuses_in(filter.status).contains(&feedback.status)
        && filter.kind.is_none_or(|kind| kind == feedback.kind)
        && tag.is_none_or(|tag| feedback.tags.contains(&tag))
        && filter.board.is_none_or(|board| match board {
            BoardFilter::Waiting => feedback.board.wants_board && !feedback.board.on_board,
            BoardFilter::Showing => feedback.board.on_board,
        })
        && search.is_none_or(|words| {
            feedback.message.to_lowercase().contains(words)
                || feedback.tags.iter().any(|tag| tag.contains(words))
        })
}

fn status_counts(everything: &[SharedFeedback]) -> StatusCounts {
    let count = |status: TriageStatus| {
        everything
            .iter()
            .filter(|feedback| feedback.status == status)
            .count() as i64
    };
    StatusCounts {
        new: count(TriageStatus::New),
        looking: count(TriageStatus::Looking),
        planned: count(TriageStatus::Planned),
        done: count(TriageStatus::Done),
        not_doing: count(TriageStatus::NotDoing),
    }
}

fn kind_counts(everything: &[SharedFeedback]) -> KindCounts {
    let count = |kind: FeedbackKind| {
        everything
            .iter()
            .filter(|feedback| feedback.kind == kind)
            .count() as i64
    };
    KindCounts {
        idea: count(FeedbackKind::Idea),
        broken: count(FeedbackKind::Broken),
        praise: count(FeedbackKind::Praise),
    }
}

fn tag_counts(everything: &[SharedFeedback]) -> Vec<TagCount> {
    let mut counts: Vec<TagCount> = Vec::new();
    for tag in everything.iter().flat_map(|feedback| feedback.tags.iter()) {
        match counts.iter_mut().find(|counted| counted.tag == *tag) {
            Some(counted) => counted.count += 1,
            None => counts.push(TagCount {
                tag: tag.clone(),
                count: 1,
            }),
        }
    }
    counts.sort_by(|first, second| {
        second
            .count
            .cmp(&first.count)
            .then(first.tag.cmp(&second.tag))
    });
    counts
}

impl Coordinate {
    pub fn is_team_inbox_admin(&self, email: &str) -> bool {
        self.team_inbox_admins.includes(email)
    }

    pub async fn team_inbox_admin_behind(&self, actor: &Actor) -> HouseholdResult<Option<String>> {
        let Some(account_id) = actor.member.account_id.as_deref() else {
            return Ok(None);
        };
        let account = account_with_id(&*self.database.lock().await, account_id).await?;
        Ok(account
            .map(|stored| stored.account.email)
            .filter(|email| self.is_team_inbox_admin(email)))
    }

    fn must_be_team_inbox_admin(&self, email: &str) -> HouseholdResult<()> {
        if self.is_team_inbox_admin(email) {
            Ok(())
        } else {
            Err(not_found())
        }
    }

    pub async fn shared_feedback_matching(
        &self,
        admin_email: &str,
        filter: &InboxFilter,
    ) -> HouseholdResult<Vec<SharedFeedback>> {
        self.must_be_team_inbox_admin(admin_email)?;
        let search = tidy_search(filter.search.as_deref());
        let everything = every_shared_feedback(&*self.database.lock().await).await?;
        Ok(everything
            .into_iter()
            .filter(|feedback| matches(feedback, filter, search.as_deref()))
            .collect())
    }

    pub async fn team_inbox(
        &self,
        admin_email: &str,
        filter: InboxFilter,
    ) -> HouseholdResult<TeamInbox> {
        let items = self.shared_feedback_matching(admin_email, &filter).await?;
        let everything = every_shared_feedback(&*self.database.lock().await).await?;
        Ok(TeamInbox {
            counts: status_counts(&everything),
            items,
        })
    }

    pub async fn team_inbox_summary(&self, admin_email: &str) -> HouseholdResult<TeamInboxSummary> {
        self.must_be_team_inbox_admin(admin_email)?;
        let everything = every_shared_feedback(&*self.database.lock().await).await?;
        Ok(TeamInboxSummary {
            total: everything.len() as i64,
            by_status: status_counts(&everything),
            by_kind: kind_counts(&everything),
            by_tag: tag_counts(&everything),
            untagged: everything
                .iter()
                .filter(|feedback| feedback.tags.is_empty())
                .count() as i64,
        })
    }

    pub async fn triage_shared_feedback(
        &self,
        admin_email: &str,
        id: &str,
        changes: TriageChanges,
    ) -> HouseholdResult<SharedFeedback> {
        self.must_be_team_inbox_admin(admin_email)?;
        let connection = self.database.lock().await;
        let current = one_shared_feedback(&connection, id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That shared feedback".into()))?;
        let status = changes.status.unwrap_or(current.status);
        let tags = match changes.tags {
            Some(tags) => tidy_tags(&tags)?,
            None => current.tags,
        };
        if let Some(is_on_board) = changes.on_board
            && set_on_board(&connection, id, is_on_board).await? == 0
        {
            return invalid("This feedback didn't ask to be shown on the ideas board.");
        }
        save_triage(&connection, id, status, &tags).await?;
        one_shared_feedback(&connection, id)
            .await?
            .ok_or_else(|| HouseholdError::NotFound("That shared feedback".into()))
    }
}
