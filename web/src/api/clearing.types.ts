import type { ActivityEntry, ChoreDraft, Place } from "./household.types";

export interface ChangeReceipt {
  cleared: number;
  change_ids: string[];
}

export interface UndoReport {
  undone: ActivityEntry[];
  not_undone: { change_id: string; reason: string }[];
}

export interface ItemChanges {
  name?: string;
  place?: Place;
  unit?: string;
  use_by?: string | null;
  low_at?: number | null;
}

export type ChoreChanges = Partial<ChoreDraft>;
