import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { ShoppingEntry, ShoppingSection } from "../api/household.types";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { useToast } from "../ui/Toast";
import { clearing } from "../api/clearing";
import { useUndoableChange } from "../undo/useUndoableChange";
import { chooseListOrder, listOrderOnThisDevice } from "./listOrder";
import type { ListOrder } from "./shopping.types";
import { useAisleMoving } from "./useAisleMoving";

async function loadShopping() {
  const [entries, members, aisles] = await Promise.all([household.shopping(), household.members(), household.shoppingAisles()]);
  return { entries, members, aisles };
}

export function useShopping() {
  const [section, setSection] = useState<ShoppingSection>("everyday");
  const [order, setOrder] = useState<ListOrder>(listOrderOnThisDevice);
  const shopping = useResource(loadShopping, useHouseholdChanges());
  const aisles = shopping.value?.aisles ?? [];
  const aisleMoving = useAisleMoving(aisles, shopping.reload);
  const toast = useToast();
  const bought = async (entry: ShoppingEntry) => {
    await household.markBought(entry.id);
    shopping.reload();
    toast.show({ text: `Bought ${entry.name}`, undo: async () => { await undoLatestChangeTo(entry.id); shopping.reload(); } });
  };
  const runUndoable = useUndoableChange(shopping.reload);
  const takeOff = (entry: ShoppingEntry) => runUndoable({
    act: () => clearing.takeOffShopping(entry.id),
    doneWords: `Took ${entry.name} off the list.`,
    failedWords: `Couldn’t take ${entry.name} off. It’s still on the list.`,
  });
  const chooseOrder = (next: ListOrder) => {
    chooseListOrder(next);
    setOrder(next);
  };
  return {
    shopping,
    entries: shopping.value?.entries ?? [],
    members: shopping.value?.members ?? [],
    aisles,
    order,
    chooseOrder,
    aisleMoving,
    section,
    showSection: setSection,
    bought,
    takeOff,
  };
}
