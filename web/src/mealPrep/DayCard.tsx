import type { PlannedMeal } from "../api/mealPlans.types";
import { Button } from "../ui/Button";
import { splitSummary } from "./mealPrepWords";

interface DayCardProps {
  meal: PlannedMeal;
  isNext: boolean;
  onOpen: () => void;
  onCooked: (from: Element | null) => void;
}

export function DayCard({ meal, isNext, onOpen, onCooked }: DayCardProps) {
  const dayOfMonth = Number(meal.day.slice(8, 10));
  return (
    <article aria-label={meal.dish} className={`dish-card${isNext ? " dish-card-next" : ""}`}>
      <div className="dish-card-date" aria-hidden="true">
        <span className="dish-card-weekday">{meal.weekday}</span>
        <span className="dish-card-number">{dayOfMonth}</span>
      </div>
      <button type="button" className="dish-card-dish" aria-label={meal.dish} onClick={onOpen}>
        <span className="dish-card-title">{meal.dish}</span>
        <span className="muted">{splitSummary(meal)} ›</span>
      </button>
      {meal.cooked ? (
        <span className="dish-card-cooked">Cooked ✓</span>
      ) : (
        <Button isPill aria-label={`Cooked ${meal.dish}`} onClick={(event) => onCooked(event.currentTarget)}>Cooked</Button>
      )}
    </article>
  );
}
