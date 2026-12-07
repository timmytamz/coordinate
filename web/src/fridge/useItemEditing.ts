import { clearing } from "../api/clearing";
import type { ItemChanges } from "../api/clearing.types";
import { undoLatestChangeTo } from "../api/household";
import type { ItemView } from "../api/household.types";
import { useToast } from "../ui/Toast";
import { PLACE_NAMES } from "./places";

export function useItemEditing(reload: () => void, close: () => void) {
  const toast = useToast();
  const undoFor = (item: ItemView) => async () => {
    await undoLatestChangeTo(item.id);
    reload();
  };
  const change = async (item: ItemView, changes: ItemChanges) => {
    await clearing.changeItem(item.id, changes);
    reload();
    toast.show({ text: `Saved ${changes.name || item.name}`, undo: undoFor(item) });
  };
  const remove = async (item: ItemView) => {
    try {
      await clearing.removeItem(item.id);
      close();
      reload();
      toast.show({ text: `Removed ${item.name} from the ${PLACE_NAMES[item.place].toLowerCase()}.`, undo: undoFor(item) });
    } catch {
      toast.show({ text: `Couldn’t remove ${item.name}. It’s still there.`, tryAgain: () => remove(item) });
    }
  };
  return { change, remove };
}
