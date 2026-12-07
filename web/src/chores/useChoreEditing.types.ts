import type { Chore, ChoreDraft } from "../api/household.types";

export interface ChoreEditing {
  openChore: Chore | null;
  open: (chore: Chore) => void;
  close: () => void;
  save: (chore: Chore, changes: ChoreDraft) => Promise<void>;
  remove: (chore: Chore) => Promise<void>;
}
