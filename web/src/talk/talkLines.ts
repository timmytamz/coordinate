import type { ChatLine } from "../api/talk.types";

export function personLine(text: string, saidAt: string): ChatLine {
  return { speaker: "person", text, said_at: saidAt, changes: [], waiting_change: null };
}

export function linesAfterReply(lines: ChatLine[], said: string, reply: ChatLine, saidAt: string): ChatLine[] {
  return [...lines, personLine(said, saidAt), reply];
}
