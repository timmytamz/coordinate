import type { AiLinkDraft, AiLinkStatus, ChangeLine, Chat, ChatSummary, TalkReply } from "./talk.types";
import { request, requestAudio } from "./client";

const waitingPath = (waitingId: string, answer: "yes" | "no") => `/api/talk/waiting/${encodeURIComponent(waitingId)}/${answer}`;

export const talkApi = {
  status: () => request<AiLinkStatus>("GET", "/api/talk/ai"),
  link: (draft: AiLinkDraft) => request<AiLinkStatus>("PUT", "/api/talk/ai", draft),
  unlink: () => request<void>("DELETE", "/api/talk/ai"),
  startOpenRouter: () => request<{ address: string }>("POST", "/api/talk/openrouter/start"),
  finishOpenRouter: (code: string) => request<AiLinkStatus>("POST", "/api/talk/openrouter/finish", { code }),
  say: (text: string, chatId: string | null) => request<TalkReply>("POST", "/api/talk/said", { text, chat_id: chatId }),
  chats: () => request<ChatSummary[]>("GET", "/api/talk/chats"),
  chat: (chatId: string) => request<Chat>("GET", `/api/talk/chats/${encodeURIComponent(chatId)}`),
  forgetChats: () => request<void>("DELETE", "/api/talk/chats"),
  yes: (waitingId: string) => request<ChangeLine[]>("POST", waitingPath(waitingId, "yes")),
  no: (waitingId: string) => request<void>("POST", waitingPath(waitingId, "no")),
  speech: (text: string) => requestAudio("/api/talk/speech", { text }),
  undo: (activityId: string) => request<unknown>("POST", `/api/activity/${encodeURIComponent(activityId)}/undo`),
};
