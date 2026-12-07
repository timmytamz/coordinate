import { shoppingDraftFor } from "../shopping/shoppingAmount";
import { START_WITH_ONE } from "../ui/howMany";
import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { ItemView, Place, SavedFor } from "../api/household.types";
import { savings } from "../api/savings";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { useToast } from "../ui/Toast";
import { amountLabel } from "./fridgeLabels";

async function loadFridge() {
  const [everything, members, shopping, me] = await Promise.all([household.items(), household.members(), household.shopping(), household.me()]);
  return { everything, members, shopping, myId: me.id };
}

export function useFridge() {
  const [place, setPlace] = useState<Place>("fridge");
  const fridge = useResource(loadFridge, useHouseholdChanges());
  const toast = useToast();
  const showWithUndo = (text: string, recordId: string) => toast.show({ text, undo: async () => { await undoLatestChangeTo(recordId); fridge.reload(); } });
  const changeAmount = async (item: ItemView, change: number) => {
    const changed = await household.changeAmount(item.id, change);
    fridge.reload();
    showWithUndo(`${item.name}: ${amountLabel(changed)}`, item.id);
  };
  const [openItemId, setOpenItemId] = useState<string | null>(null);
  const savingChange = async (act: Promise<void>, item: ItemView, words: string) => {
    await act;
    fridge.reload();
    showWithUndo(words, item.id);
  };
  const markUsed = (item: ItemView, saving: SavedFor) => savingChange(savings.markUsed(saving.reservation_id ?? ""), item, `Used ${item.name} for ${saving.purpose}`);
  const free = (item: ItemView, saving: SavedFor) => savingChange(savings.free(saving.reservation_id ?? ""), item, `${item.name} is free again`);
  const addToShopping = async (item: ItemView) => {
    const isListed = (fridge.value?.shopping ?? []).some((entry) => entry.bought_at === null && entry.name.toLowerCase() === item.name.toLowerCase());
    if (isListed) return toast.show({ text: `${item.name} is already on the shopping list` });
    await household.addToShopping(shoppingDraftFor(item.name, "everyday", START_WITH_ONE));
    fridge.reload();
    toast.show({ text: `${item.name} is on the shopping list` });
  };
  const everything = fridge.value?.everything ?? [];
  return {
    fridge,
    openItem: everything.find((item) => item.id === openItemId) ?? null,
    openSavings: setOpenItemId,
    myId: fridge.value?.myId ?? "",
    markUsed,
    free,
    addToShopping,
    everything,
    members: fridge.value?.members ?? [],
    shopping: fridge.value?.shopping ?? [],
    place,
    showPlace: setPlace,
    changeAmount,
  };
}
