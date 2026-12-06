import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { AisleName, ShoppingEntry } from "../api/household.types";
import { useToast } from "../ui/Toast";

export function useAisleMoving(aisles: AisleName[], reload: () => void) {
  const [movingEntry, setMovingEntry] = useState<ShoppingEntry | null>(null);
  const toast = useToast();
  const nameOf = (aisle: string) => aisles.find((known) => known.aisle === aisle)?.name ?? aisle;
  const move = async (entry: ShoppingEntry, aisle: string): Promise<void> => {
    setMovingEntry(null);
    try {
      await household.moveToAisle(entry.id, aisle);
    } catch {
      toast.show({ text: `Couldn’t move ${entry.name}. Check your connection.`, tryAgain: () => move(entry, aisle) });
      return;
    }
    reload();
    toast.show({ text: `${entry.name} moved to ${nameOf(aisle)}`, undo: async () => { await undoLatestChangeTo(entry.id); reload(); } });
  };
  return {
    movingEntry,
    startMoving: setMovingEntry,
    stopMoving: () => setMovingEntry(null),
    moveTo: (aisle: string) => (movingEntry ? move(movingEntry, aisle) : Promise.resolve()),
  };
}
