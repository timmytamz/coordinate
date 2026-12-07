import type { ShoppingEntry } from "../api/household.types";

export type ListOrder = "by_aisle" | "as_added";

export interface AisleGroup {
  aisle: string;
  name: string;
  entries: ShoppingEntry[];
}

export interface ShoppingRowActions {
  changeAisle: (entry: ShoppingEntry) => void;
  bought: (entry: ShoppingEntry) => void;
  takeOff: (entry: ShoppingEntry) => void;
}
