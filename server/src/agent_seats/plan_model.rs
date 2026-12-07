use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use super::model::SeatName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanWay {
    ClaudePlan,
    GrokEmail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentsRunOn {
    Subscription,
    ApiKey,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PlanDraft {
    pub fire_address: Option<String>,
    pub fire_token: Option<String>,
    pub email_to: Option<String>,
    pub resend_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StoredPlan {
    pub household_id: String,
    pub seat: SeatName,
    pub member_id: String,
    pub member_name: String,
    pub way: PlanWay,
    pub address: String,
    pub sealed_secret: String,
    pub stopped_working: bool,
    pub added_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanView {
    pub name: SeatName,
    pub agent: &'static str,
    pub way: PlanWay,
    pub owner: String,
    pub is_yours: bool,
    pub wakes: String,
    pub stopped_working: bool,
    pub wakes_this_hour: i64,
    pub most_wakes_an_hour: i64,
    pub added_at: NaiveDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RunsOnChoice {
    pub agents_run_on: AgentsRunOn,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThreadRunsOnChoice {
    pub post_id: String,
    pub agents_run_on: AgentsRunOn,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThreadRunning {
    pub agents_run_on: Option<AgentsRunOn>,
    pub can_choose_how_agents_run: bool,
    pub agents_on_their_way: Vec<String>,
}
