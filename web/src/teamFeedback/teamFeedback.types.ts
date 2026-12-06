import type { FeedbackKind } from "../feedback/feedback.types";

export type TriageStatus = "new" | "looking" | "planned" | "done" | "not_doing";

export type StatusFilter = "open" | "done" | "not_doing" | "everything";

export interface InboxFilter {
  search: string;
  kind: FeedbackKind | null;
  status: StatusFilter;
  tag: string;
}

export interface SharedFeedback {
  id: string;
  kind: FeedbackKind;
  message: string;
  app_version: string;
  received_at: string;
  status: TriageStatus;
  tags: string[];
  reply_email: string | null;
}

export type StatusCounts = Record<TriageStatus, number>;

export interface TeamInbox {
  counts: StatusCounts;
  items: SharedFeedback[];
}

export interface TriageChanges {
  status?: TriageStatus;
  tags?: string[];
}

export interface InboxAccess {
  can_read_team_feedback: boolean;
}

export interface SharedFeedbackCardProps {
  feedback: SharedFeedback;
  onChanged: () => void;
}

export interface InboxFiltersProps {
  filter: InboxFilter;
  onChange: (filter: InboxFilter) => void;
}

export interface InboxListProps {
  inbox: TeamInbox;
  filter: InboxFilter;
  onClear: () => void;
  onChanged: () => void;
}
