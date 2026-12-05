import type { Tone } from "../ui/ui.types";

export type FeedbackKind = "idea" | "broken" | "praise";

export type TeamSharing = "only_here" | "sent_to_team" | "could_not_reach_team";

export interface FeedbackKindChoice {
  value: FeedbackKind;
  label: string;
  tone: Tone;
}

export interface FeedbackDraft {
  kind: FeedbackKind;
  message: string;
  share_with_team: boolean;
  reply_email?: string;
}

export interface SentFeedback {
  id: string;
  kind: FeedbackKind;
  message: string;
  sent_at: string;
  team_sharing: TeamSharing;
}

export interface ShareWithTeamProps {
  isSharing: boolean;
  onSharingChange: (isSharing: boolean) => void;
  replyEmail: string;
  onReplyEmailChange: (email: string) => void;
  emailProblem: string | null;
}
