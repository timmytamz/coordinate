import type { TeamSharing } from "./feedback.types";

const LONGEST_NAME_IN_LABEL = 6;

const SHARING_LABELS: Record<TeamSharing, string> = {
  only_here: "Only in this home",
  sent_to_team: "Sent to the team",
  could_not_reach_team: "Couldn’t reach the team",
};

const SHARING_ACTIONS: Record<TeamSharing, string | null> = {
  only_here: "Send to the team",
  could_not_reach_team: "Try again",
  sent_to_team: null,
};

const SAVED_STATUSES: Record<TeamSharing, string> = {
  only_here: "Thanks, your feedback is saved.",
  sent_to_team: "Thanks, saved here and sent to the Coordinate team.",
  could_not_reach_team: "Saved here. We couldn’t reach the Coordinate team, so it’s marked Try again below.",
};

export const WHAT_IS_SENT = ["What kind it is, and your words", "The Coordinate version and the date", "Your email, only if you add one below"];

export const WHAT_IS_NOT_SENT =
  "Never sent: your name, account email, or household data. Shared notes go to Tim (hosted on Vercel/Turso, possibly outside Australia), may be sorted with AI (never your email), and are kept up to 2 years. Deleting here deletes the team’s copy too. Please omit others’ private details.";

export function sharingLabel(state: TeamSharing): string {
  return SHARING_LABELS[state];
}

export function sharingAction(state: TeamSharing): string | null {
  return SHARING_ACTIONS[state];
}

export function savedStatusFor(state: TeamSharing): string {
  return SAVED_STATUSES[state];
}

function shortName(message: string): string {
  const words = message.trim().split(/\s+/);
  return words.length > LONGEST_NAME_IN_LABEL ? `${words.slice(0, LONGEST_NAME_IN_LABEL).join(" ")}…` : words.join(" ");
}

export function takeOffBoardLabel(message: string): string {
  return `Take “${shortName(message)}” off the ideas board`;
}

export function deleteLabel(message: string, state: TeamSharing): string {
  const named = `Delete “${shortName(message)}”`;
  return state === "sent_to_team" ? `${named} here and from the team` : named;
}
