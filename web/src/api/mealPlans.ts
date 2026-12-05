import { request } from "./client";
import type { MealPlan } from "./mealPlans.types";

const cookedPath = (planId: string, mealId: string) => `/api/meal-plans/${planId}/meals/${mealId}/cooked`;

export const mealPlans = {
  current: () => request<MealPlan[]>("GET", "/api/meal-plans"),
  cooked: (planId: string, mealId: string) => request<MealPlan>("POST", cookedPath(planId, mealId)),
  notCooked: (planId: string, mealId: string) => request<MealPlan>("DELETE", cookedPath(planId, mealId)),
};
