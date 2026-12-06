use chrono::Duration;

use super::board_store::{
    add_vote, forget_voter, ideas_on_board, remove_vote, take_off_board, vote_count,
    votes_from_network_since,
};
use super::model::{BoardIdea, BoardQuery, BoardSort, IdeasBoard, TriageStatus, VoteCount};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::secrets::fingerprint;

const LONGEST_VOTER: usize = 200;
const DAILY_VOTES_PER_NETWORK: i64 = 500;
const NETWORK_SIGNING_PREFIX: &str = "team-feedback-voter-network:";
const NOT_A_VOTER: &str = "";
const TOO_MANY_VOTES: &str = "Lots of votes have come from here today. Please try again tomorrow.";

fn is_finished(idea: &BoardIdea) -> bool {
    idea.status == TriageStatus::Done
}

fn is_open(idea: &BoardIdea) -> bool {
    !matches!(idea.status, TriageStatus::Done | TriageStatus::NotDoing)
}

fn arranged(ideas: Vec<BoardIdea>, sort: BoardSort) -> Vec<BoardIdea> {
    let mut chosen: Vec<BoardIdea> = ideas
        .into_iter()
        .filter(|idea| match sort {
            BoardSort::Finished => is_finished(idea),
            BoardSort::Votes | BoardSort::Newest => is_open(idea),
        })
        .collect();
    if sort == BoardSort::Votes {
        chosen.sort_by(|first, second| second.votes.cmp(&first.votes));
    }
    chosen
}

fn hidden_voter(voter: &str) -> HouseholdResult<String> {
    let voter = voter.trim();
    if voter.is_empty() || voter.len() > LONGEST_VOTER {
        return invalid("A vote needs to say who is voting.");
    }
    Ok(fingerprint(voter))
}

fn idea_not_on_board() -> HouseholdError {
    HouseholdError::NotFound("That idea".into())
}

impl Coordinate {
    pub async fn ideas_board(
        &self,
        voter: Option<&str>,
        query: BoardQuery,
    ) -> HouseholdResult<IdeasBoard> {
        self.team_inbox_must_be_open()?;
        let voter = match voter {
            Some(voter) => hidden_voter(voter)?,
            None => NOT_A_VOTER.to_string(),
        };
        let ideas = ideas_on_board(&*self.database.lock().await, &voter).await?;
        Ok(IdeasBoard {
            ideas: arranged(ideas, query.sort),
        })
    }

    pub async fn vote_on_idea(
        &self,
        network: &str,
        voter: &str,
        idea_id: &str,
        is_voting: bool,
    ) -> HouseholdResult<VoteCount> {
        self.team_inbox_must_be_open()?;
        let voter = hidden_voter(voter)?;
        let connection = self.database.lock().await;
        let ideas = ideas_on_board(&connection, &voter).await?;
        if !ideas.iter().any(|idea| idea.id == idea_id && is_open(idea)) {
            return Err(idea_not_on_board());
        }
        if is_voting {
            let network = self
                .secret
                .sign(&format!("{NETWORK_SIGNING_PREFIX}{network}"));
            let now = self.clock.now();
            if votes_from_network_since(&connection, &network, now - Duration::days(1)).await?
                >= DAILY_VOTES_PER_NETWORK
            {
                return Err(HouseholdError::TooMany(TOO_MANY_VOTES.into()));
            }
            add_vote(&connection, idea_id, &voter, &network, now).await?;
        } else {
            remove_vote(&connection, idea_id, &voter).await?;
        }
        vote_count(&connection, idea_id, &voter).await
    }

    pub async fn take_idea_off_board(
        &self,
        idea_id: &str,
        removal_key: &str,
    ) -> HouseholdResult<()> {
        self.team_inbox_must_be_open()?;
        let removed = take_off_board(
            &*self.database.lock().await,
            idea_id,
            &fingerprint(removal_key),
        )
        .await?;
        if removed == 0 {
            return Err(idea_not_on_board());
        }
        Ok(())
    }

    pub async fn forget_board_voter(&self, voter: &str) -> HouseholdResult<()> {
        self.team_inbox_must_be_open()?;
        forget_voter(&*self.database.lock().await, &hidden_voter(voter)?).await
    }
}
