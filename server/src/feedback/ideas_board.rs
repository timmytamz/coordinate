use serde::de::DeserializeOwned;

use super::board_choice::forget_board_choice;
use super::model::SentFeedback;
use super::sharing_store::sharing_of;
use super::team_delivery::{TeamAnswer, TeamUnreachable};
use crate::household::Household;
use crate::members::model::Actor;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::ServerSecret;
use crate::team_feedback::model::{BoardQuery, BoardSort, IdeasBoard, VoteCount};

const VOTER_SIGNING_PREFIX: &str = "ideas-board-voter:";
const BOARD_UNREACHABLE: &str =
    "The ideas board can't be reached right now. Please try again soon.";
const VOTING_NEEDS_AN_ACCOUNT: &str = "Only people with a Coordinate account can vote.";
const NOT_FOUND: u16 = 404;
const TOO_MANY: u16 = 429;

pub fn board_voter(secret: &ServerSecret, account_id: &str) -> String {
    secret.sign(&format!("{VOTER_SIGNING_PREFIX}{account_id}"))
}

fn sort_word(sort: BoardSort) -> &'static str {
    match sort {
        BoardSort::Votes => "votes",
        BoardSort::Newest => "newest",
        BoardSort::Finished => "finished",
    }
}

fn board_unreachable() -> HouseholdError {
    HouseholdError::Unavailable(BOARD_UNREACHABLE.into())
}

fn idea_not_found() -> HouseholdError {
    HouseholdError::NotFound("That idea".into())
}

fn is_plain_idea_id(idea_id: &str) -> bool {
    !idea_id.is_empty()
        && idea_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn board_answer<T: DeserializeOwned>(
    answer: Result<TeamAnswer, TeamUnreachable>,
) -> HouseholdResult<T> {
    let answer = answer.map_err(|_| board_unreachable())?;
    match answer.status {
        200..=299 => serde_json::from_value(answer.body).map_err(|_| board_unreachable()),
        NOT_FOUND => Err(idea_not_found()),
        TOO_MANY => Err(HouseholdError::TooMany(
            answer.body["error"]
                .as_str()
                .unwrap_or(BOARD_UNREACHABLE)
                .to_string(),
        )),
        _ => Err(board_unreachable()),
    }
}

impl Household {
    fn voter_for(&self, actor: &Actor) -> Option<String> {
        actor
            .member
            .account_id
            .as_deref()
            .map(|account_id| board_voter(&self.secret, account_id))
    }

    pub async fn ideas_board(
        &self,
        actor: &Actor,
        query: BoardQuery,
    ) -> HouseholdResult<IdeasBoard> {
        let voter = self.voter_for(actor).unwrap_or_default();
        let sort = format!("?sort={}", sort_word(query.sort));
        let answer = self.team_delivery.board(&sort, &voter).await;
        let board_was_missing = matches!(
            &answer,
            Ok(TeamAnswer {
                status: NOT_FOUND,
                ..
            })
        );
        if board_was_missing {
            return Err(board_unreachable());
        }
        board_answer(answer)
    }

    pub async fn vote_on_idea(
        &self,
        actor: &Actor,
        idea_id: &str,
        is_voting: bool,
    ) -> HouseholdResult<VoteCount> {
        let voter = self
            .voter_for(actor)
            .ok_or_else(|| HouseholdError::Forbidden(VOTING_NEEDS_AN_ACCOUNT.into()))?;
        if !is_plain_idea_id(idea_id) {
            return Err(idea_not_found());
        }
        board_answer(self.team_delivery.vote(idea_id, &voter, is_voting).await)
    }

    pub async fn take_my_feedback_off_board(
        &self,
        actor: &Actor,
        feedback_id: &str,
    ) -> HouseholdResult<SentFeedback> {
        self.my_one_feedback(actor, feedback_id).await?;
        let sharing =
            sharing_of(&*self.database.lock().await, &actor.member.id, feedback_id).await?;
        if let Some((receipt, address)) =
            sharing.and_then(|record| record.receipt.zip(record.team_address))
        {
            self.team_delivery
                .take_off_board(&address, &receipt)
                .await
                .map_err(|_| board_unreachable())?;
        }
        forget_board_choice(&*self.database.lock().await, feedback_id).await?;
        self.my_one_feedback(actor, feedback_id).await
    }
}
