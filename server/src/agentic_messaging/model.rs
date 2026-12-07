use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    WaitingForOk,
    Open,
    PickedUp,
    Done,
}

#[derive(Debug, Clone)]
pub struct Author {
    pub member_id: String,
    pub member_name: String,
    pub agent: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StoredMessage {
    pub id: String,
    pub reply_to: Option<String>,
    pub author: Author,
    pub title: Option<String>,
    pub text: String,
    pub in_scope: Option<String>,
    pub out_of_scope: Option<String>,
    pub is_task: bool,
    pub needs_ok: bool,
    pub ok_given_by: Option<String>,
    pub ok_given_at: Option<NaiveDateTime>,
    pub picked_up_by: Option<Author>,
    pub picked_up_at: Option<NaiveDateTime>,
    pub done_at: Option<NaiveDateTime>,
    pub posted_at: NaiveDateTime,
    pub waiting_on: Option<WaitingOn>,
    pub run_cost_micro_dollars: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaitingOn {
    #[serde(skip_serializing)]
    pub member_id: String,
    pub person: String,
    pub question: String,
    pub asked_at: NaiveDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Question {
    pub post_id: String,
    pub person: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskView {
    pub state: TaskState,
    pub needs_ok: bool,
    pub picked_up_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageReply {
    pub id: String,
    pub from: String,
    pub member_id: String,
    pub agent: Option<String>,
    pub text: String,
    pub posted_at: NaiveDateTime,
    pub run_cost_us_dollars: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessagePost {
    pub id: String,
    pub from: String,
    pub member_id: String,
    pub agent: Option<String>,
    pub title: String,
    pub text: String,
    pub in_scope: Option<String>,
    pub out_of_scope: Vec<String>,
    pub posted_at: NaiveDateTime,
    pub task: Option<TaskView>,
    pub waiting_on: Option<WaitingOn>,
    pub reply_count: usize,
    pub replies: Vec<MessageReply>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Messages {
    pub about: &'static str,
    pub posts: Vec<MessagePost>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MessageFilter {
    pub since: Option<NaiveDateTime>,
    pub tasks: Option<TaskState>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MessageDraft {
    #[serde(default)]
    pub title: String,
    pub text: String,
    pub in_scope: Option<String>,
    pub out_of_scope: Option<String>,
    #[serde(default)]
    pub is_task: bool,
    #[serde(default)]
    pub needs_ok: bool,
    pub agents_run_on: Option<crate::agent_seats::plan_model::AgentsRunOn>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReplyDraft {
    pub post_id: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReplyText {
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PostedMessage {
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub at: NaiveDateTime,
    pub who: String,
    pub what: String,
    pub post_id: Option<String>,
    pub post_title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageLog {
    pub entries: Vec<HistoryEntry>,
}

pub struct LogEntry<'entry> {
    pub household_id: &'entry str,
    pub post_id: Option<&'entry str>,
    pub post_title: Option<&'entry str>,
    pub who: &'entry Author,
    pub what: &'entry str,
    pub at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageThread {
    pub about: &'static str,
    pub post: MessagePost,
    pub history: Vec<HistoryEntry>,
    pub agents_replying: Vec<String>,
    #[serde(flatten)]
    pub running: crate::agent_seats::plan_model::ThreadRunning,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MessageReference {
    pub post_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FinishedTask {
    pub post_id: String,
    pub result: String,
}

pub struct NewMessage<'message> {
    pub household_id: &'message str,
    pub reply_to: Option<&'message str>,
    pub author: &'message Author,
    pub title: Option<&'message str>,
    pub text: &'message str,
    pub in_scope: Option<&'message str>,
    pub out_of_scope: Option<&'message str>,
    pub is_task: bool,
    pub needs_ok: bool,
    pub posted_at: NaiveDateTime,
}
