import type { MealPlan, PlannedIngredient, PlannedMeal } from "../../src/api/mealPlans.types";

export function fromHome(name: string, amount: string | null = null): PlannedIngredient {
  return { name, amount, status: "from_home", place: "fridge" };
}

export function toBuy(name: string, amount: string | null = null): PlannedIngredient {
  return { name, amount, status: "to_buy", place: null };
}

export function plannedMeal(dish: string, ingredients: PlannedIngredient[], overrides: Partial<PlannedMeal> = {}): PlannedMeal {
  return { id: dish, day: "2026-12-07", weekday: "Mon", dish, cooked: false, ingredients, recipe: null, ...overrides };
}

export function mealPlan(overrides: Partial<MealPlan> = {}): MealPlan {
  return {
    id: "plan", title: "Dinners for two", starts_on: "2026-12-07", ends_on: "2026-12-11",
    budget: 120, estimated_spend: 49, budget_left: 71, unpriced_count: 0, from_home_count: 10, to_buy_count: 10,
    meals: [], to_buy: [], from_home: [], ...overrides,
  };
}
