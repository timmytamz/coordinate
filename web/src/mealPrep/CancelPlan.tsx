import { useState } from "react";
import { clearing } from "../api/clearing";
import type { MealPlan } from "../api/mealPlans.types";
import { useQuickAdd } from "../quickAdd/QuickAddProvider";
import { Button } from "../ui/Button";
import { ConfirmSheet } from "../ui/ConfirmSheet";
import { cancelPlanQuestion } from "../undo/clearingWords";
import { useUndoableChange } from "../undo/useUndoableChange";

export function CancelPlan({ plan, onCancelled }: { plan: MealPlan; onCancelled: () => void }) {
  const [isAsking, setIsAsking] = useState(false);
  const { noteChange } = useQuickAdd();
  const runUndoable = useUndoableChange(() => {
    onCancelled();
    noteChange();
  });
  const cancel = () => {
    setIsAsking(false);
    void runUndoable({ act: () => clearing.cancelMealPlan(plan.id), doneWords: `Cancelled ${plan.title}.`, failedWords: `Couldn’t cancel ${plan.title}. It’s still on.` });
  };
  return (
    <>
      <Button isPill isDanger onClick={() => setIsAsking(true)}>Cancel plan…</Button>
      {isAsking && <ConfirmSheet {...cancelPlanQuestion(plan.meals.length)} keepLabel="Keep the plan" onConfirm={cancel} onKeep={() => setIsAsking(false)} />}
    </>
  );
}
