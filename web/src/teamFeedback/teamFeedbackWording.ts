import type { Choice } from "../ui/ui.types";
import type { InboxFilter, TriageStatus } from "./teamFeedback.types";

const STATUS_LABELS: Record<TriageStatus, string> = {
  new: "New",
  looking: "Looking at it",
  planned: "Planned",
  done: "Done",
  not_doing: "Not doing",
};

export const TRIAGE_STATUSES: TriageStatus[] = ["new", "looking", "planned", "done", "not_doing"];

export const STATUS_FILTER_CHOICES: Choice[] = [
  { value: "open", label: "Open (new, looking, planned)" },
  { value: "done", label: "Done" },
  { value: "not_doing", label: "Not doing" },
  { value: "everything", label: "Everything" },
];

export const KIND_FILTER_CHOICES: Choice[] = [
  { value: "", label: "All kinds" },
  { value: "idea", label: "Ideas" },
  { value: "broken", label: "Broken" },
  { value: "praise", label: "Praise" },
];

export const BOARD_FILTER_CHOICES: Choice[] = [
  { value: "", label: "Any" },
  { value: "waiting", label: "Waiting for the board" },
  { value: "showing", label: "On the board" },
];

export const CONTACT_DETAILS_WARNING = "Coordinate spotted what may be an email, phone number or street address. Check for names too before showing it on the board.";

export const BOARD_CHECK_NOTE = "Before approving, check the words hold no names, addresses or other personal details.";

export const EMPTY_FILTER: InboxFilter = { search: "", kind: null, status: "open", tag: "", board: null };

export function triageStatusLabel(status: TriageStatus): string {
  return STATUS_LABELS[status];
}

export function tagsFromText(text: string): string[] {
  return text
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

export function inboxQuery(filter: InboxFilter): string {
  const query = new URLSearchParams({ status: filter.status });
  if (filter.search.trim()) query.set("search", filter.search.trim());
  if (filter.kind) query.set("kind", filter.kind);
  if (filter.tag.trim()) query.set("tag", filter.tag.trim());
  if (filter.board) query.set("board", filter.board);
  return `?${query.toString()}`;
}

export function spreadsheetButtonLabel(rows: number): string {
  return rows === 1 ? "Download this 1 as a spreadsheet (CSV)" : `Download these ${rows} as a spreadsheet (CSV)`;
}
