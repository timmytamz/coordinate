import type { ReactNode } from "react";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { MealPrepPlan } from "./MealPrepPlan";
import { MealPrepFirstRun } from "./PlanParts";
import { useMealPlans } from "./useMealPlans";

interface MealPrepSectionProps {
  otherMealPrepShopping: ReactNode | null;
  onBought: (entryId: string) => Promise<void>;
}

export function MealPrepSection({ otherMealPrepShopping, onBought }: MealPrepSectionProps) {
  const { plans, current, cook } = useMealPlans();
  const buyThenRefresh = async (entryId: string) => {
    await onBought(entryId);
    plans.reload();
  };
  if (plans.isLoading && !plans.value) return <LoadingPlaceholder label="Loading the meal plan" panels={1} rows={3} />;
  if (!current) return otherMealPrepShopping ?? <MealPrepFirstRun />;
  return (
    <>
      <MealPrepPlan plan={current} onCooked={(meal, from) => cook(current, meal, from)} onBought={buyThenRefresh} onCancelled={plans.reload} />
      {otherMealPrepShopping}
    </>
  );
}
