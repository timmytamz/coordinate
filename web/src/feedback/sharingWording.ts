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
  "Not sent: your name, account email, household, other feedback, or anything else in Coordinate. It goes to Tim, who makes Coordinate, on its site (hosted by Vercel and Turso, possibly outside Australia). He may use AI tools to sort it; your email is never given to them. Kept up to 2 years. Delete it here and the team’s copy goes too. Leave out other people’s names and details.";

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
