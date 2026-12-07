import type { FeedbackKind } from "../feedback/feedback.types";
import type { Choice } from "../ui/ui.types";
import type { BoardIdea, BoardPlace, BoardSort, VoteCount } from "./ideasBoard.types";

const MONTH_NAMES = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export const BOARD_SORT_CHOICES: Choice[] = [
  { value: "votes", label: "Most votes" },
  { value: "newest", label: "Newest" },
  { value: "finished", label: "Done" },
];

export const BOARD_KIND_CHOICES: Choice[] = [
  { value: "", label: "All kinds" },
  { value: "idea", label: "Ideas" },
  { value: "broken", label: "Broken" },
];

export const BOARD_EXPLAINER =
  "Ideas and problems people chose to share, checked by the Coordinate team before they show. No names or emails. Vote for what you want most; one vote each, and you can take it back.";

export const BOARD_TICK_HINT =
  "Only your words and the kind show, never your name or email. The team checks it first and may leave it off. Off unless you tick it.";

export function votesLabel(votes: number): string {
  return votes === 1 ? "1 vote" : `${votes.toLocaleString("en-AU")} votes`;
}

export function voteButtonLabel(idea: BoardIdea): string {
  const action = idea.has_my_vote ? "Remove your vote for" : "Vote for";
  return `${action} “${idea.message}”, ${votesLabel(idea.votes)}`;
}

export function sharedMonthLabel(sharedMonth: string): string {
  const [year, month] = sharedMonth.split("-");
  return `Shared ${MONTH_NAMES[Number(month) - 1]} ${year}`;
}

export function ideasBoardQuery(sort: BoardSort): string {
  return `?sort=${sort}`;
}

export function ideasOfKind(ideas: BoardIdea[], kind: FeedbackKind | null): BoardIdea[] {
  return kind ? ideas.filter((idea) => idea.kind === kind) : ideas;
}

export function votedOnce(idea: BoardIdea): VoteCount {
  return idea.has_my_vote ? { votes: idea.votes - 1, has_my_vote: false } : { votes: idea.votes + 1, has_my_vote: true };
}

export function boardPlaceLabel(place: BoardPlace): string | null {
  if (place.on_board) return `On the board · ${votesLabel(place.votes)}`;
  return place.wants_board ? "Asks to be on the board" : null;
}
