import { ApiProblem } from "../api/problems";
import type { Ask, AskAnswer, AskState } from "../api/asks.types";
import type { Tone } from "../ui/ui.types";

const STATE_LABELS: Record<AskState, string> = {
  waiting: "Waiting for your answer",
  allowed: "Allowed once",
  done: "Done",
  said_no: "Said no",
  taken_back: "Taken back",
  ran_out: "Ran out",
};
const STATE_TONES: Record<AskState, Tone> = { waiting: "butter", allowed: "sky", done: "stone", said_no: "pink", taken_back: "pink", ran_out: "stone" };
const STILL_NEEDS_YOU: AskState[] = ["waiting", "allowed"];
const WHEN: Intl.DateTimeFormatOptions = { day: "numeric", month: "short", hour: "numeric", minute: "2-digit" };
const AN_UNNAMED_AI = "Your AI";
const OFFLINE = "You’re offline, so your AI is still waiting. Reconnect, then answer again.";
export const WAITING_WORDS = "Nothing happens until you answer. Your AI can’t answer for you.";
export const ALLOWED_WORDS = "It has 30 minutes to do it, once. Go back to your AI and tell it you’ve allowed it.";
export const NOT_YOU_WORDS = "If you didn’t ask your AI for this, tap Don’t allow. Closing this leaves your AI waiting.";
export const HISTORY_WORDS = "Big actions wait for your answer: deleting the household, backups and spreadsheets, new owners, removing people, invites and paid replies. Only you see this list. Kept 30 days.";
export const NO_ASKS_WORDS = "Your AIs haven’t asked for anything big in the last 30 days.";

export function stateLabel(state: AskState): string {
  return STATE_LABELS[state];
}

export function stateTone(state: AskState): Tone {
  return STATE_TONES[state];
}

export function asksOnCards(asks: Ask[]): Ask[] {
  return asks.filter((ask) => STILL_NEEDS_YOU.includes(ask.state));
}

function nameOf(ask: Ask): string {
  return ask.agent ?? AN_UNNAMED_AI;
}

export function askedLine(ask: Ask): string {
  return `${nameOf(ask)} · ${new Date(ask.asked_at.replace(" ", "T")).toLocaleString("en-AU", WHEN)}`;
}

export function allowedTitle(ask: Ask): string {
  return `${ask.wants.replace(" wants to ", " can ")}, once`;
}

export function answeredWords(ask: Ask, answer: AskAnswer): string {
  if (answer === "allow") return `Allowed once. ${nameOf(ask)} has 30 minutes to do it.`;
  if (answer === "refuse") return `${nameOf(ask)} was told no. Nothing was changed.`;
  return "Taken back. Nothing was changed.";
}

export function answerProblemWords(problem: unknown): string {
  if (problem instanceof ApiProblem && problem.kind === "refused") return problem.message;
  return OFFLINE;
}
