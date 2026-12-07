use super::records::RecordKind;

const SAVE_AGENT_NOTE: &str = "INSERT INTO notes (id, household_id, member_id, agent, transcript, summary, posted_at) VALUES (?1, ?2, json_extract(?3, '$.member_id'), json_extract(?3, '$.agent'), json_extract(?3, '$.transcript'), json_extract(?3, '$.summary'), json_extract(?3, '$.posted_at')) ON CONFLICT(id) DO NOTHING";
const LOAD_AGENT_NOTE: &str = "SELECT json_object('member_id', member_id, 'agent', agent, 'transcript', transcript, 'summary', summary, 'posted_at', posted_at) FROM notes WHERE id = ?1 AND household_id = ?2";

pub fn save_statement(kind: RecordKind) -> String {
    match kind {
        RecordKind::AgentNote => SAVE_AGENT_NOTE.to_string(),
        _ => format!(
            "INSERT INTO {table} (id, household_id, body) VALUES (?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET body = excluded.body WHERE {table}.household_id = excluded.household_id",
            table = kind.table()
        ),
    }
}

pub fn load_statement(kind: RecordKind) -> String {
    match kind {
        RecordKind::AgentNote => LOAD_AGENT_NOTE.to_string(),
        _ => format!(
            "SELECT body FROM {} WHERE id = ?1 AND household_id = ?2",
            kind.table()
        ),
    }
}
