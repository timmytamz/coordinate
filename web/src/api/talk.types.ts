export type AiProvider = "openrouter" | "anthropic" | "openai" | "xai" | "google" | "ollama";

export interface LinkedAi {
  provider: AiProvider;
  name: string;
  model: string;
  can_speak: boolean;
  linked_at: string;
}

export interface AiLinkStatus {
  linked: LinkedAi | null;
  home_ai_allowed: boolean;
}

export interface AiLinkDraft {
  provider: AiProvider;
  key?: string;
  model?: string;
  address?: string;
}

export interface ChangeLine {
  activity_id: string;
  summary: string;
}

export interface WaitingChange {
  id: string;
  question: string;
}

export interface ChatLine {
  speaker: "person" | "ai";
  text: string;
  said_at: string;
  changes: ChangeLine[];
  waiting_change: WaitingChange | null;
}

export interface TalkReply {
  chat_id: string;
  reply: ChatLine;
}

export interface ChatSummary {
  id: string;
  title: string;
  last_said_at: string;
}

export interface Chat {
  id: string;
  title: string;
  lines: ChatLine[];
}
