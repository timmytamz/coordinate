import type { AgentsRunOn, ThreadRunning } from "./agentSeats.types";

export type TaskState = "waiting_for_ok" | "open" | "picked_up" | "done";

export interface TaskView {
  state: TaskState;
  needs_ok: boolean;
  picked_up_by: string | null;
}

export interface WaitingOn {
  person: string;
  question: string;
  asked_at: string;
}

export interface MessageReply {
  id: string;
  from: string;
  member_id: string;
  agent: string | null;
  text: string;
  posted_at: string;
  run_cost_us_dollars: number | null;
}

export interface MessagePost {
  id: string;
  from: string;
  member_id: string;
  agent: string | null;
  title: string;
  text: string;
  in_scope: string | null;
  out_of_scope: string[];
  posted_at: string;
  task: TaskView | null;
  waiting_on: WaitingOn | null;
  reply_count: number;
  replies: MessageReply[];
}

export interface Messages {
  about: string;
  posts: MessagePost[];
}

export interface HistoryEntry {
  at: string;
  who: string;
  what: string;
}

export interface MessageThread extends ThreadRunning {
  about: string;
  post: MessagePost;
  history: HistoryEntry[];
  agents_replying: string[];
}

export interface MessageDraft {
  title: string;
  text: string;
  is_task: boolean;
  in_scope?: string;
  out_of_scope?: string;
  agents_run_on?: AgentsRunOn;
}

export interface PostedMessage {
  id: string;
}
