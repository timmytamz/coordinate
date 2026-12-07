import { request } from "./client";
import type { AgentsRunOn, ThreadRunning } from "./agentSeats.types";
import type { MessageDraft, MessageThread, Messages, PostedMessage } from "./agenticMessaging.types";

export const agenticMessaging = {
  messages: () => request<Messages>("GET", "/api/messages"),
  thread: (postId: string) => request<MessageThread>("GET", `/api/messages/${postId}`),
  post: (draft: MessageDraft) => request<PostedMessage>("POST", "/api/messages", draft),
  reply: (postId: string, text: string) => request<PostedMessage>("POST", `/api/messages/${postId}/replies`, { text }),
  answer: (postId: string, text: string) => request<PostedMessage>("POST", `/api/messages/${postId}/answer`, { text }),
  giveOk: (postId: string) => request<void>("POST", `/api/messages/${postId}/ok`),
  remove: (postId: string) => request<void>("DELETE", `/api/messages/${postId}`),
  chooseRunsOn: (postId: string, agentsRunOn: AgentsRunOn) => request<ThreadRunning>("PUT", `/api/messages/${postId}/agents-run-on`, { agents_run_on: agentsRunOn }),
};
