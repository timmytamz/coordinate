use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    ConnectYourAi,
    AddASecondAi,
    HowAgentsReply,
    SendATestMessage,
}

#[derive(Debug, Deserialize)]
pub struct StepToSkip {
    pub step: String,
}

#[derive(Debug, Serialize)]
pub struct SetupStepView {
    pub step: SetupStep,
    pub title: &'static str,
    pub is_done: bool,
    pub is_skipped: bool,
    pub detail: Option<String>,
    pub how_an_agent_helps: &'static str,
}

#[derive(Debug, Serialize)]
pub struct SetupProgress {
    pub steps: Vec<SetupStepView>,
    pub done_count: usize,
    pub step_count: usize,
    pub next_step: Option<SetupStep>,
    pub is_finished: bool,
    pub is_hidden: bool,
}

pub struct RepliesSetUp {
    pub agent: String,
    pub owner: String,
    pub is_yours: bool,
    pub way: RepliesPaidBy,
}

pub enum RepliesPaidBy {
    ApiKey { daily_limit_us_dollars: f64 },
    Plan { plan_name: String },
}

pub struct SetupFacts {
    pub my_agents: Vec<String>,
    pub household_agents: Vec<String>,
    pub replies_set_up: Vec<RepliesSetUp>,
    pub has_agent_message: bool,
    pub skipped: Vec<SetupStep>,
    pub is_hidden: bool,
}
