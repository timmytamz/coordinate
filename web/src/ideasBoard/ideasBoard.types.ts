import type { FeedbackKind } from "../feedback/feedback.types";
import type { TriageStatus } from "../teamFeedback/teamFeedback.types";

export type BoardSort = "votes" | "newest" | "finished";

export interface BoardIdea {
  id: string;
  kind: FeedbackKind;
  message: string;
  status: TriageStatus;
  votes: number;
  has_my_vote: boolean;
  shared_month: string;
}

export interface IdeasBoard {
  ideas: BoardIdea[];
}

export interface VoteCount {
  votes: number;
  has_my_vote: boolean;
}

export interface BoardPlace {
  wants_board: boolean;
  on_board: boolean;
  votes: number;
}

export interface IdeaCardProps {
  idea: BoardIdea;
}
