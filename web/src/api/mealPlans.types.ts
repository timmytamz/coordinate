import type { Place } from "./household.types";

export type IngredientStatus = "from_home" | "to_buy" | "missing_now" | "amount_unclear";

export interface PlannedIngredient {
  name: string;
  amount: string | null;
  status: IngredientStatus;
  place: Place | null;
}

export interface RecipeStep {
  text: string;
  minutes: number | null;
}

export interface Recipe {
  serves: number | null;
  steps: RecipeStep[];
  total_minutes: number | null;
}

export interface PlannedMeal {
  id: string;
  day: string;
  weekday: string;
  dish: string;
  cooked: boolean;
  ingredients: PlannedIngredient[];
  recipe: Recipe | null;
}

export interface MealPrepToBuy {
  id: string;
  name: string;
  amount: string | null;
  estimated_cost: number | null;
  bought: boolean;
  sent_to: string | null;
  for_days: string[];
}

export interface MealPrepFromHome {
  item_id: string;
  name: string;
  amount: string | null;
  place: Place;
  for_days: string[];
}

export interface MealPlan {
  id: string;
  title: string;
  starts_on: string | null;
  ends_on: string | null;
  budget: number | null;
  estimated_spend: number;
  budget_left: number | null;
  unpriced_count: number;
  from_home_count: number;
  to_buy_count: number;
  meals: PlannedMeal[];
  to_buy: MealPrepToBuy[];
  from_home: MealPrepFromHome[];
}
