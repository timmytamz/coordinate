use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::feedback::model::FeedbackKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriageStatus {
    New,
    Looking,
    Planned,
    Done,
    NotDoing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusFilter {
    #[default]
    Open,
    Done,
    NotDoing,
    Everything,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboxFilter {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub kind: Option<FeedbackKind>,
    #[serde(default)]
    pub status: StatusFilter,
    #[serde(default)]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SharedFeedback {
    pub id: String,
    pub kind: FeedbackKind,
    pub message: String,
    pub app_version: String,
    pub received_at: NaiveDateTime,
    pub status: TriageStatus,
    pub tags: Vec<String>,
    pub reply_email: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SharedFeedbackForAgents {
    pub id: String,
    pub kind: FeedbackKind,
    pub message: String,
    pub app_version: String,
    pub received_at: NaiveDateTime,
    pub status: TriageStatus,
    pub tags: Vec<String>,
    pub has_reply_email: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StatusCounts {
    pub new: i64,
    pub looking: i64,
    pub planned: i64,
    pub done: i64,
    pub not_doing: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TeamInbox {
    pub counts: StatusCounts,
    pub items: Vec<SharedFeedback>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagCount {
    pub tag: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KindCounts {
    pub idea: i64,
    pub broken: i64,
    pub praise: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TeamInboxSummary {
    pub total: i64,
    pub by_status: StatusCounts,
    pub by_kind: KindCounts,
    pub by_tag: Vec<TagCount>,
    pub untagged: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriageChanges {
    #[serde(default)]
    pub status: Option<TriageStatus>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InboxAccess {
    pub can_read_team_feedback: bool,
}
