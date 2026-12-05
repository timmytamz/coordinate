import { mealPlans } from "../api/mealPlans";
import type { MealPlan, PlannedMeal } from "../api/mealPlans.types";
import { useResource } from "../api/useResource";
import { useCelebrations } from "../motion/CelebrationProvider";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { useToast } from "../ui/Toast";

export function useMealPlans() {
  const plans = useResource(mealPlans.current, useHouseholdChanges());
  const toast = useToast();
  const celebrations = useCelebrations();
  const cook = async (plan: MealPlan, meal: PlannedMeal, from: Element | null) => {
    await mealPlans.cooked(plan.id, meal.id);
    celebrations.celebrateTick(from);
    plans.reload();
    toast.show({
      text: `${meal.dish} cooked. Its share came out of the inventory.`,
      undo: async () => {
        await mealPlans.notCooked(plan.id, meal.id);
        plans.reload();
      },
    });
  };
  return { plans, current: plans.value?.[0] ?? null, cook };
}
