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

type Open = { meal: PlannedMeal; isCooking: boolean } | null;

export function MealPrepPlan({ plan, onCooked, onBought, onCancelled }: MealPrepPlanProps) {
  const [open, setOpen] = useState<Open>(null);
  const nextId = nextMealToCook(plan, localToday());
  return (
    <div className="meal-prep">
      <div>
        <h2 className="meal-prep-title">{plan.title}</h2>
        <span className="muted">{plan.meals.length} dishes · {plan.from_home_count} things from home · {plan.to_buy_count} to buy</span>
      </div>
      <BudgetPanel plan={plan} />
      <div className="dish-cards">
        {plan.meals.map((meal) => (
          <DayCard key={meal.id} meal={meal} isNext={meal.id === nextId} onOpen={() => setOpen({ meal, isCooking: false })} onCooked={(from) => onCooked(meal, from)} />
        ))}
      </div>
      <ToBuyForMealPrep plan={plan} onBought={onBought} />
      <AlreadyAtHome plan={plan} />
      <div className="sheet-actions"><CancelPlan plan={plan} onCancelled={onCancelled} /></div>
      {open && !open.isCooking && <DishSheet meal={open.meal} onClose={() => setOpen(null)} onStartCooking={() => setOpen({ meal: open.meal, isCooking: true })} />}
      {open?.isCooking && <CookMode meal={open.meal} onClose={() => setOpen(null)} />}
    </div>
  );
}
