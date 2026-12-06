use serde_json::Value;

use super::team_delivery::{
    REMOVAL_KEY_HEADER, TeamAnswer, TeamCall, TeamDelivery, TeamMethod, TeamReceipt,
    TeamSubmission, TeamUnreachable, VOTER_HEADER,
};

const NOT_FOUND: u16 = 404;

fn succeeded(answer: TeamAnswer) -> Result<Value, TeamUnreachable> {
    if (200..300).contains(&answer.status) {
        Ok(answer.body)
    } else {
        Err(TeamUnreachable)
    }
}

fn gone_or_succeeded(answer: TeamAnswer) -> Result<(), TeamUnreachable> {
    if answer.status == NOT_FOUND || (200..300).contains(&answer.status) {
        Ok(())
    } else {
        Err(TeamUnreachable)
    }
}

fn call(method: TeamMethod, address: String) -> TeamCall {
    TeamCall {
        method,
        address,
        headers: Vec::new(),
        body: None,
    }
}

impl TeamDelivery {
    async fn send(&self, call: TeamCall) -> Result<TeamAnswer, TeamUnreachable> {
        self.transport.send(call).await
    }

    pub async fn deliver(
        &self,
        submission: &TeamSubmission,
    ) -> Result<TeamReceipt, TeamUnreachable> {
        let mut posting = call(TeamMethod::Post, self.address.clone());
        posting.body = Some(serde_json::to_value(submission).map_err(|_| TeamUnreachable)?);
        let body = succeeded(self.send(posting).await?)?;
        serde_json::from_value(body).map_err(|_| TeamUnreachable)
    }

    pub async fn withdraw(
        &self,
        address: &str,
        receipt: &TeamReceipt,
    ) -> Result<(), TeamUnreachable> {
        let mut removing = call(TeamMethod::Delete, format!("{address}/{}", receipt.id));
        removing
            .headers
            .push((REMOVAL_KEY_HEADER, receipt.removal_key.clone()));
        gone_or_succeeded(self.send(removing).await?)
    }

    pub async fn take_off_board(
        &self,
        address: &str,
        receipt: &TeamReceipt,
    ) -> Result<(), TeamUnreachable> {
        let mut removing = call(
            TeamMethod::Delete,
            format!("{address}/{}/board", receipt.id),
        );
        removing
            .headers
            .push((REMOVAL_KEY_HEADER, receipt.removal_key.clone()));
        gone_or_succeeded(self.send(removing).await?)
    }

    pub async fn board(&self, query: &str, voter: &str) -> Result<Value, TeamUnreachable> {
        let mut reading = call(TeamMethod::Get, format!("{}/board{query}", self.address));
        reading.headers.push((VOTER_HEADER, voter.to_string()));
        succeeded(self.send(reading).await?)
    }

    pub async fn vote(
        &self,
        idea_id: &str,
        voter: &str,
        is_voting: bool,
    ) -> Result<Value, TeamUnreachable> {
        let method = if is_voting {
            TeamMethod::Post
        } else {
            TeamMethod::Delete
        };
        let mut voting = call(method, format!("{}/board/{idea_id}/vote", self.address));
        voting.headers.push((VOTER_HEADER, voter.to_string()));
        succeeded(self.send(voting).await?)
    }

    pub async fn forget_voter(&self, voter: &str) -> Result<(), TeamUnreachable> {
        let mut forgetting = call(TeamMethod::Delete, format!("{}/board/votes", self.address));
        forgetting.headers.push((VOTER_HEADER, voter.to_string()));
        gone_or_succeeded(self.send(forgetting).await?)
    }
}
