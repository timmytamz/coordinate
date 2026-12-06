use super::model::SharedFeedback;
use super::rules::stored_status;
use crate::feedback::store::stored_kind;

const HEADINGS: &str = "received_at,kind,status,tags,app_version,reply_email,message";
const FORMULA_STARTS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];

fn spreadsheet_cell(text: &str) -> String {
    let defused = if text.starts_with(FORMULA_STARTS) {
        format!("'{text}")
    } else {
        text.to_string()
    };
    format!("\"{}\"", defused.replace('"', "\"\""))
}

fn spreadsheet_row(feedback: &SharedFeedback) -> String {
    [
        feedback.received_at.format("%Y-%m-%d %H:%M").to_string(),
        stored_kind(feedback.kind).to_string(),
        stored_status(feedback.status).to_string(),
        feedback.tags.join("; "),
        feedback.app_version.clone(),
        feedback.reply_email.clone().unwrap_or_default(),
        feedback.message.clone(),
    ]
    .iter()
    .map(|cell| spreadsheet_cell(cell))
    .collect::<Vec<_>>()
    .join(",")
}

pub fn shared_feedback_spreadsheet(feedback: &[SharedFeedback]) -> String {
    let mut lines = vec![HEADINGS.to_string()];
    lines.extend(feedback.iter().map(spreadsheet_row));
    lines.join("\r\n") + "\r\n"
}
