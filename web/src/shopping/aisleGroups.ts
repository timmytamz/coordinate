import type { AisleName, ShoppingEntry } from "../api/household.types";
import type { AisleGroup } from "./shopping.types";

const OTHER_AISLE = "other";

export function aisleOf(entry: ShoppingEntry, aisles: AisleName[]): string {
  return aisles.some((known) => known.aisle === entry.aisle) && entry.aisle ? entry.aisle : OTHER_AISLE;
}

export function aisleNameOf(entry: ShoppingEntry, aisles: AisleName[]): string {
  const aisle = aisleOf(entry, aisles);
  return aisles.find((known) => known.aisle === aisle)?.name ?? "Other";
}

export function groupedByAisle(entries: ShoppingEntry[], aisles: AisleName[]): AisleGroup[] {
  return aisles
    .map((known) => ({ ...known, entries: entries.filter((entry) => aisleOf(entry, aisles) === known.aisle) }))
    .filter((group) => group.entries.length > 0);
}
