use chrono::NaiveDateTime;
use serde::Serialize;

use crate::platform::records::RecordKind;

#[derive(Debug, Clone, Serialize)]
pub struct ActivityEntry {
    pub id: String,
    pub member_id: String,
    pub member_name: String,
    pub agent: Option<String>,
    pub summary: String,
    pub record_kind: RecordKind,
    pub record_id: String,
    #[serde(skip_serializing)]
    pub before_body: Option<String>,
    pub happened_at: NaiveDateTime,
    pub undone_at: Option<NaiveDateTime>,
}

pub struct Change<'change> {
    pub summary: String,
    pub record_kind: RecordKind,
    pub record_id: &'change str,
    pub before_body: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ChangeReceipt {
    pub cleared: usize,
    pub change_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NotUndone {
    pub change_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UndoReport {
    pub undone: Vec<ActivityEntry>,
    pub not_undone: Vec<NotUndone>,
}
