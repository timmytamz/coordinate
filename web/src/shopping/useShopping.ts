import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { ShoppingEntry, ShoppingSection } from "../api/household.types";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { useToast } from "../ui/Toast";

async function loadShopping() {
  const [entries, members] = await Promise.all([household.shopping(), household.members()]);
  return { entries, members };
}

export function useShopping() {
  const [section, setSection] = useState<ShoppingSection>("everyday");
  const shopping = useResource(loadShopping, useHouseholdChanges());
  const toast = useToast();
  const bought = async (entry: ShoppingEntry) => {
    await household.markBought(entry.id);
    shopping.reload();
    toast.show({ text: `Bought ${entry.name}`, undo: async () => { await undoLatestChangeTo(entry.id); shopping.reload(); } });
  };
  return {
    shopping,
    entries: shopping.value?.entries ?? [],
    members: shopping.value?.members ?? [],
    section,
    showSection: setSection,
    bought,
  };
}
