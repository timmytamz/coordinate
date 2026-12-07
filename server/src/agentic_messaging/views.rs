use chrono::NaiveDateTime;

use super::model::{MessagePost, MessageReply, StoredMessage, TaskView};
use super::rules::{author_label, out_of_scope_lines, task_state};
use crate::agent_seats::prices::in_us_dollars;

pub fn reply_view(reply: &StoredMessage) -> MessageReply {
    MessageReply {
        id: reply.id.clone(),
        from: author_label(&reply.author),
        member_id: reply.author.member_id.clone(),
        agent: reply.author.agent.clone(),
        text: reply.text.clone(),
        posted_at: reply.posted_at,
        run_cost_us_dollars: reply.run_cost_micro_dollars.map(in_us_dollars),
    }
}

fn task_view(thread: &StoredMessage, now: NaiveDateTime) -> Option<TaskView> {
    thread.is_task.then(|| TaskView {
        state: task_state(thread, now),
        needs_ok: thread.needs_ok,
        picked_up_by: thread.picked_up_by.as_ref().map(author_label),
    })
}

pub fn post_view(
    thread: &StoredMessage,
    replies: &[&StoredMessage],
    replies_shown: usize,
    now: NaiveDateTime,
) -> MessagePost {
    let skipped = replies.len().saturating_sub(replies_shown);
    MessagePost {
        id: thread.id.clone(),
        from: author_label(&thread.author),
        member_id: thread.author.member_id.clone(),
        agent: thread.author.agent.clone(),
        title: thread.title.clone().unwrap_or_default(),
        text: thread.text.clone(),
        in_scope: thread.in_scope.clone(),
        out_of_scope: out_of_scope_lines(thread.out_of_scope.as_deref()),
        posted_at: thread.posted_at,
        task: task_view(thread, now),
        waiting_on: thread.waiting_on.clone(),
        reply_count: replies.len(),
        replies: replies[skipped..]
            .iter()
            .map(|reply| reply_view(reply))
            .collect(),
    }
}
