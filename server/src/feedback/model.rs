use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    Idea,
    Broken,
    Praise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamSharing {
    OnlyHere,
    SentToTeam,
    CouldNotReachTeam,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackDraft {
    pub kind: FeedbackKind,
    pub message: String,
    #[serde(default)]
    pub share_with_team: bool,
    #[serde(default)]
    pub reply_email: Option<String>,
    #[serde(default)]
    pub show_on_board: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharingRequest {
    #[serde(default)]
    pub reply_email: Option<String>,
    #[serde(default)]
    pub show_on_board: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SentFeedback {
    pub id: String,
    pub kind: FeedbackKind,
    pub message: String,
    pub sent_at: NaiveDateTime,
    pub team_sharing: TeamSharing,
    pub asked_for_board: bool,
}
