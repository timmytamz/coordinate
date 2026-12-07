use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::talk::model::AiProvider;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatName {
    Claude,
    Grok,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaysWith {
    Anthropic,
    Xai,
    Openrouter,
    TalkOpenrouter,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeatDraft {
    pub pays_with: PaysWith,
    pub key: Option<String>,
    pub model: Option<String>,
    pub daily_limit_us_dollars: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SeatChange {
    pub model: Option<String>,
    pub daily_limit_us_dollars: Option<f64>,
    pub is_paused: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeatReference {
    pub seat: SeatName,
}

#[derive(Debug, Clone)]
pub struct StoredSeat {
    pub household_id: String,
    pub seat: SeatName,
    pub member_id: String,
    pub member_name: String,
    pub provider: AiProvider,
    pub model: String,
    pub sealed_key: String,
    pub daily_limit_micro_dollars: i64,
    pub is_paused: bool,
    pub key_stopped_working: bool,
    pub added_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct SeatView {
    pub name: SeatName,
    pub agent: &'static str,
    pub key_owner: String,
    pub is_yours: bool,
    pub pays_with: AiProvider,
    pub model: String,
    pub daily_limit_us_dollars: f64,
    pub spent_today_us_dollars: f64,
    pub replies_today: i64,
    pub is_paused: bool,
    pub key_stopped_working: bool,
    pub limit_reached: bool,
    pub added_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelChoice {
    pub model: &'static str,
    pub openrouter_model: &'static str,
    pub label: &'static str,
    pub blurb: &'static str,
    pub us_dollars_per_million_read: f64,
    pub us_dollars_per_million_written: f64,
    pub us_dollars_per_reply: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelChoices {
    pub claude: Vec<ModelChoice>,
    pub grok: Vec<ModelChoice>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SeatsOverview {
    pub seats: Vec<SeatView>,
    pub subscriptions: Vec<super::plan_model::PlanView>,
    pub spent_today_us_dollars: f64,
    pub daily_limit_us_dollars: f64,
    pub most_agent_replies_in_a_row: usize,
    pub model_choices: ModelChoices,
    pub can_use_talk_openrouter: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WakeReason {
    Mentioned,
    Task,
    Conversation,
}

#[derive(Debug, Clone)]
pub struct Wakeup {
    pub id: String,
    pub household_id: String,
    pub seat: SeatName,
    pub thread_id: String,
    pub reason: WakeReason,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DaySpending {
    pub spent_micro_dollars: i64,
    pub replies: i64,
}
