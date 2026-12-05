import type { IngredientStatus, MealPlan, PlannedMeal } from "../api/mealPlans.types";
import type { BudgetWords, Folded } from "./mealPrepWords.types";

const SECONDS_IN_A_MINUTE = 60;

export function money(dollars: number): string {
  return `$${dollars.toFixed(2)}`;
}

function countOf(meal: PlannedMeal, statuses: IngredientStatus[]): number {
  return meal.ingredients.filter((ingredient) => statuses.includes(ingredient.status)).length;
}

export function splitSummary(meal: PlannedMeal): string {
  if (meal.ingredients.length === 0) return "No ingredients listed";
  const atHome = countOf(meal, ["from_home", "amount_unclear"]);
  const buying = countOf(meal, ["to_buy"]);
  const missing = countOf(meal, ["missing_now"]);
  if (atHome === meal.ingredients.length) return `All ${atHome} from home`;
  const parts = [atHome > 0 && `${atHome} from home`, buying > 0 && `${buying} to buy`, missing > 0 && `${missing} missing now`];
  return parts.filter(Boolean).join(" · ");
}

export function budgetWords(plan: MealPlan): BudgetWords {
  const needPrice = plan.unpriced_count > 0 ? ` · ${plan.unpriced_count} need a price` : "";
  const left = plan.budget_left;
  if (plan.budget === null || left === null) return { spend: money(plan.estimated_spend), budget: null, standing: null, isOver: false };
  const standing = left < 0 ? `About ${money(-left)} over` : `${money(left)} left`;
  return { spend: money(plan.estimated_spend), budget: `budget ${money(plan.budget)}`, standing: `${standing}${needPrice}`, isOver: left < 0 };
}

export function foldAfter<Thing>(things: Thing[], count: number): Folded<Thing> {
  return { shown: things.slice(0, count), hiddenCount: Math.max(0, things.length - count) };
}

export function dishFacts(meal: PlannedMeal): string[] {
  const count = meal.ingredients.length;
  const facts = [
    meal.recipe?.serves ? `Serves ${meal.recipe.serves}` : null,
    meal.recipe?.total_minutes ? `${meal.recipe.total_minutes} min` : null,
    `${count} ${count === 1 ? "ingredient" : "ingredients"}`,
  ];
  return facts.filter((fact): fact is string => fact !== null);
}

export function nextMealToCook(plan: MealPlan, today: string): string | null {
  return plan.meals.find((meal) => !meal.cooked && meal.day >= today)?.id ?? null;
}

export function timerText(secondsLeft: number): string {
  const minutes = Math.floor(secondsLeft / SECONDS_IN_A_MINUTE);
  const seconds = secondsLeft % SECONDS_IN_A_MINUTE;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}
