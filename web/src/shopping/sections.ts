import type { ShoppingEntry, ShoppingSection } from "../api/household.types";

export const SHOPPING_SECTIONS: ShoppingSection[] = ["everyday", "meal_prep"];

export const SECTION_NAMES: Record<ShoppingSection, string> = { everyday: "Everyday", meal_prep: "Meal prep" };

export const NOTHING_IN_SECTION: Record<ShoppingSection, string> = {
  everyday: "Nothing to buy yet. Use Add to start the list.",
  meal_prep: "No meal prep items yet. Ask your AI to plan the week, or add items yourself.",
};

export function entriesIn(entries: ShoppingEntry[], section: ShoppingSection): ShoppingEntry[] {
  return entries.filter((entry) => entry.section === section);
}
