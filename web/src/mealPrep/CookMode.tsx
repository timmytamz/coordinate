import { useEffect, useState } from "react";
import type { PlannedMeal, RecipeStep } from "../api/mealPlans.types";
import { Button } from "../ui/Button";
import { timerText } from "./mealPrepWords";
import { useStepTimer } from "./useStepTimer";

interface CookModeProps {
  meal: PlannedMeal;
  onClose: () => void;
}

function StepTimer({ step }: { step: RecipeStep }) {
  const timer = useStepTimer(step.minutes);
  if (!step.minutes) return null;
  const buttonLabel = timer.isRunning ? "Pause timer" : timer.secondsLeft === 0 ? "Restart timer" : "Start timer";
  return (
    <div className="cook-timer">
      <span role="timer" className="cook-timer-time">{timerText(timer.secondsLeft)}</span>
      <Button isStrong isPill onClick={timer.toggle}>{buttonLabel}</Button>
    </div>
  );
}

export function CookMode({ meal, onClose }: CookModeProps) {
  const steps = meal.recipe?.steps ?? [];
  const [stepIndex, setStepIndex] = useState(0);
  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  const step = steps[stepIndex];
  if (!step) return null;
  const isLast = stepIndex === steps.length - 1;
  return (
    <section role="dialog" aria-modal="true" aria-label={`Cooking ${meal.dish}`} className="cook-mode">
      <div className="cook-head">
        <strong>{meal.dish}</strong>
        <Button isPill onClick={onClose}>Close</Button>
      </div>
      <div className="cook-progress" aria-hidden="true">
        {steps.map((_, index) => <span key={index} className={index <= stepIndex ? "cook-progress-done" : ""} />)}
      </div>
      <span className="kicker">Step {stepIndex + 1} of {steps.length}</span>
      <p className="cook-step">{step.text}</p>
      <StepTimer key={stepIndex} step={step} />
      <div className="cook-actions">
        <Button isPill disabled={stepIndex === 0} onClick={() => setStepIndex(stepIndex - 1)}>Back</Button>
        <Button isStrong isPill onClick={isLast ? onClose : () => setStepIndex(stepIndex + 1)}>{isLast ? "Done" : "Next step"}</Button>
      </div>
    </section>
  );
}
