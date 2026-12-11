import { useState } from "react";
import type { MealPlan, PlannedMeal } from "../api/mealPlans.types";
import { localToday } from "../time/formatting";
import { CookMode } from "./CookMode";
import { CancelPlan } from "./CancelPlan";
import { DayCard } from "./DayCard";
import { DishSheet } from "./DishSheet";
import { nextMealToCook } from "./mealPrepWords";
import { AlreadyAtHome, BudgetPanel, ToBuyForMealPrep } from "./PlanParts";

interface MealPrepPlanProps {
  plan: MealPlan;
  onCooked: (meal: PlannedMeal, from: Element | null) => void;
  onBought: (entryId: string) => void;
  onCancelled: () => void;
}

type Open = { mealId: string; isCooking: boolean } | null;

export function MealPrepPlan({ plan, onCooked, onBought, onCancelled }: MealPrepPlanProps) {
  const [open, setOpen] = useState<Open>(null);
  const openMeal = open ? plan.meals.find((meal) => meal.id === open.mealId) ?? null : null;
  const nextId = nextMealToCook(plan, localToday());
  const dishWords = `${plan.meals.length} ${plan.meals.length === 1 ? "dish" : "dishes"}`;
  const homeWords = `${plan.from_home_count} ${plan.from_home_count === 1 ? "thing" : "things"} from home`;
  return (
    <div className="meal-prep">
      <div>
        <h2 className="meal-prep-title">{plan.title}</h2>
        <span className="muted">{dishWords} · {homeWords} · {plan.to_buy_count} to buy</span>
      </div>
      <BudgetPanel plan={plan} />
      <div className="dish-cards">
        {plan.meals.map((meal) => (
          <DayCard key={meal.id} meal={meal} isNext={meal.id === nextId} onOpen={() => setOpen({ mealId: meal.id, isCooking: false })} onCooked={(from) => onCooked(meal, from)} />
        ))}
      </div>
      <ToBuyForMealPrep plan={plan} onBought={onBought} />
      <AlreadyAtHome plan={plan} />
      <div className="sheet-actions"><CancelPlan plan={plan} onCancelled={onCancelled} /></div>
      {openMeal && !open?.isCooking && <DishSheet meal={openMeal} onClose={() => setOpen(null)} onStartCooking={() => setOpen({ mealId: openMeal.id, isCooking: true })} />}
      {openMeal && open?.isCooking && <CookMode meal={openMeal} onClose={() => setOpen(null)} />}
    </div>
  );
}
