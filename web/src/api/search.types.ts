export type SearchKind = "item" | "shopping" | "chore" | "meal_plan" | "meal" | "note" | "person";

export type Closeness = "exact" | "close" | "fuzzy";

export interface SearchResult {
  kind: SearchKind;
  id: string;
  title: string;
  detail: string;
  parent_id?: string;
  closeness: Closeness;
}
