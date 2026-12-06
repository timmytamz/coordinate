import type { SearchResult } from "../api/search.types";

export const SEARCH_PLACEHOLDER = "Lemons, bin night, Sam…";
export const SEARCH_INTRO = "Search food, shopping, chores, meals, notes and people. Typos are fine.";
export const SEARCH_FAILED = "Search isn't working right now. What you typed is kept.";
export const KEYBOARD_HELP = "Use ↑ and ↓ to pick, Enter to open, Esc to close.";

export function resultsAnnouncement(results: SearchResult[]): string {
  if (results.length > 0 && results.every((result) => result.closeness === "fuzzy")) return "Did you mean…";
  return results.length === 1 ? "1 result" : `${results.length} results`;
}

export function nothingFoundText(query: string): string {
  return `Nothing called “${query.trim()}” at home. Check the spelling, or add it to shopping.`;
}

export function foundAnnouncement(name: string, place: string): string {
  return `Showing ${name} in ${place}`;
}
