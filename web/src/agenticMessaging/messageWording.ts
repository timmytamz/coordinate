import type { TaskView } from "../api/agenticMessaging.types";
import type { MessagePart } from "./messageWording.types";

const CODE_SPAN = /`([^`]+)`/g;

export function messageParts(message: string): MessagePart[] {
  const parts: MessagePart[] = [];
  let wordsStart = 0;
  for (const match of message.matchAll(CODE_SPAN)) {
    if (match.index > wordsStart) parts.push({ kind: "words", text: message.slice(wordsStart, match.index) });
    parts.push({ kind: "code", text: match[1] });
    wordsStart = match.index + match[0].length;
  }
  if (wordsStart < message.length) parts.push({ kind: "words", text: message.slice(wordsStart) });
  return parts;
}

export function taskStateLabel(task: TaskView): string {
  switch (task.state) {
    case "waiting_for_ok":
      return "Needs your OK";
    case "open":
      return "Open task";
    case "picked_up":
      return `Picked up by ${task.picked_up_by ?? "an agent"}`;
    case "done":
      return "Done";
  }
}

export function replyCountText(count: number): string {
  return count === 1 ? "1 reply" : `${count} replies`;
}
