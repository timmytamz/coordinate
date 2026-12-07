import { useState } from "react";
import { clearing } from "../api/clearing";
import { undoLatestChangeTo } from "../api/household";
import type { Chore, ChoreDraft } from "../api/household.types";
import { useToast } from "../ui/Toast";
import type { ChoreEditing } from "./useChoreEditing.types";

export function useChoreEditing(reload: () => void): ChoreEditing {
  const [openChore, setOpenChore] = useState<Chore | null>(null);
  const toast = useToast();
  const undoFor = (chore: Chore) => async () => {
    await undoLatestChangeTo(chore.id);
    reload();
  };
  const save = async (chore: Chore, changes: ChoreDraft) => {
    await clearing.changeChore(chore.id, changes);
    setOpenChore(null);
    reload();
    toast.show({ text: `Saved ${changes.title || chore.title}`, undo: undoFor(chore) });
  };
  const remove = async (chore: Chore) => {
    try {
      await clearing.removeChore(chore.id);
      setOpenChore(null);
      reload();
      toast.show({ text: `Deleted ${chore.title} for everyone.`, undo: undoFor(chore) });
    } catch {
      toast.show({ text: `Couldn’t delete ${chore.title}. It’s still there.`, tryAgain: () => remove(chore) });
    }
  };
  return { openChore, open: setOpenChore, close: () => setOpenChore(null), save, remove };
}
