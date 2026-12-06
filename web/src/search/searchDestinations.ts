import type { SearchKind, SearchResult } from "../api/search.types";

export const FOUND_PARAMETER = "found";

export const KIND_LABELS: Record<SearchKind, string> = {
  item: "Inventory",
  shopping: "Shopping",
  chore: "Chores",
  meal_plan: "Meal prep",
  meal: "Meal prep",
  note: "Notes",
  person: "People",
};

const PAGE_FOR_KIND: Record<SearchKind, string> = {
  item: "/fridge",
  shopping: "/shopping",
  chore: "/chores",
  meal_plan: "/shopping",
  meal: "/shopping",
  note: "/",
  person: "/people",
};

const KINDS_WITH_A_ROW_TO_SHOW: SearchKind[] = ["item", "shopping"];

export function destinationFor(result: SearchResult): string {
  const page = PAGE_FOR_KIND[result.kind];
  return KINDS_WITH_A_ROW_TO_SHOW.includes(result.kind) ? `${page}?${FOUND_PARAMETER}=${encodeURIComponent(result.id)}` : page;
}
