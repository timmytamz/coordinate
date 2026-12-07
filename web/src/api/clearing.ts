import { request } from "./client";
import type { ChangeReceipt, ChoreChanges, ItemChanges, UndoReport } from "./clearing.types";
import type { Chore, ItemView, Place, ShoppingSection } from "./household.types";

export const clearing = {
  clearPlace: (place: Place) => request<ChangeReceipt>("POST", "/api/items/clear", { place }),
  changeItem: (itemId: string, changes: ItemChanges) => request<ItemView>("PATCH", `/api/items/${itemId}`, changes),
  removeItem: (itemId: string) => request<void>("DELETE", `/api/items/${itemId}`),
  takeOffShopping: (entryId: string) => request<ChangeReceipt>("DELETE", `/api/shopping/${entryId}`),
  clearShopping: (section: ShoppingSection | null) => request<ChangeReceipt>("POST", "/api/shopping/clear", { section }),
  changeChore: (choreId: string, changes: ChoreChanges) => request<Chore>("PATCH", `/api/chores/${choreId}`, changes),
  removeChore: (choreId: string) => request<void>("DELETE", `/api/chores/${choreId}`),
  cancelMealPlan: (planId: string) => request<ChangeReceipt>("DELETE", `/api/meal-plans/${planId}`),
  clearNotes: () => request<ChangeReceipt>("POST", "/api/notes/clear"),
  clearNote: (noteId: string) => request<ChangeReceipt>("DELETE", `/api/notes/${noteId}`),
  undoAll: (receipt: ChangeReceipt) => request<UndoReport>("POST", "/api/activity/undo-many", { change_ids: receipt.change_ids }),
};
