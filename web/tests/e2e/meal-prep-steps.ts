import type { Page } from "@playwright/test";
import type { AgentTool } from "./household-fixture";
import { openShoppingList } from "./quick-add-steps";

const DAY_IN_MS = 24 * 60 * 60 * 1000;

export function daysFromNow(days: number): string {
  const day = new Date(Date.now() + days * DAY_IN_MS);
  const local = new Date(day.getTime() - day.getTimezoneOffset() * 60 * 1000);
  return local.toISOString().slice(0, 10);
}

const need = (name: string, quantity: number, unit = "", estimated_cost?: number) => ({ name, quantity, unit, estimated_cost });

export const STIR_FRY = "Chicken & spinach stir-fry";
export const TRAYBAKE = "Lemon salmon traybake";

export async function stockTheKitchen(useTool: AgentTool): Promise<void> {
  const pantry = ["Garlic", "Onion", "Cumin", "Turmeric"].map((name) => ({ name, place: "pantry", quantity: 5 }));
  await useTool("add_items", { items: [
    { name: "Chicken thighs", place: "fridge", quantity: 500, unit: "g" },
    { name: "Spinach", place: "fridge", quantity: 2, unit: "bags" },
    { name: "Rice", place: "pantry", quantity: 1, unit: "kg" },
    ...pantry,
  ] });
}

export async function planTheWeek(useTool: AgentTool, budget: number): Promise<void> {
  const stirFry = {
    day: daysFromNow(1), dish: STIR_FRY,
    ingredients: [need("Chicken thighs", 500, "g"), need("Spinach", 1, "bag"), need("Rice", 300, "g"), need("Garlic", 2), need("Onion", 1), need("Cumin", 1), need("Turmeric", 1), need("Ginger", 1, "knob", 1.5)],
    recipe: { serves: 2, steps: [{ text: "Cook the rice" }, { text: "Stir-fry the chicken", minutes: 8 }, { text: "Wilt in the spinach", minutes: 2 }] },
  };
  const traybake = { day: daysFromNow(2), dish: TRAYBAKE, ingredients: [need("Salmon fillets", 2, "", 14), need("Potatoes", 600, "g", 3)] };
  await useTool("plan_meals", { title: "Dinners for two", budget, meals: [stirFry, traybake] });
}

export async function openMealPrep(page: Page): Promise<void> {
  await openShoppingList(page);
  await page.getByRole("tablist", { name: "Which list" }).getByRole("tab", { name: /Meal prep/ }).click();
}

export const dayCard = (page: Page, dish: string) => page.getByRole("article", { name: dish });
export const dishSheet = (page: Page, dish: string) => page.getByRole("dialog", { name: dish });
