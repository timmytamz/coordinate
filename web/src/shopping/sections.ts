import type { ShoppingEntry, ShoppingSection } from "../api/household.types";

export const SHOPPING_SECTIONS: ShoppingSection[] = ["everyday", "meal_prep"];

export const SECTION_NAMES: Record<ShoppingSection, string> = { everyday: "Everyday", meal_prep: "Meal prep" };

export const NOTHING_IN_SECTION: Record<ShoppingSection, string> = {
  everyday: "Nothing to buy. Tap Add to put something on the list.",
  meal_prep: "Nothing for meal prep yet. Ask your AI to plan the week’s meals and it adds what’s missing here, or tap Add.",
};

export function entriesIn(entries: ShoppingEntry[], section: ShoppingSection): ShoppingEntry[] {
  return entries.filter((entry) => entry.section === section);
}
