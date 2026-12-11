import { useEffect, useState } from "react";
import type { PlannedIngredient, PlannedMeal } from "../api/mealPlans.types";
import { longDate } from "../time/formatting";
import { Button } from "../ui/Button";
import { dishFacts, foldAfter } from "./mealPrepWords";

const FROM_HOME_SHOWN_AT_FIRST = 4;

interface DishSheetProps {
  meal: PlannedMeal;
  onClose: () => void;
  onStartCooking: () => void;
}

function IngredientList({ label, ingredients }: { label: string; ingredients: PlannedIngredient[] }) {
  return (
    <ul aria-label={label} className="dish-ingredients">
      {ingredients.map((ingredient) => (
        <li key={ingredient.name} className="dish-ingredient">
          <span>{ingredient.name}</span>
          <span className="dish-amount">{ingredient.amount ?? ""}</span>
        </li>
      ))}
    </ul>
  );
}

function Ingredients({ meal }: { meal: PlannedMeal }) {
  const [isShowingAll, setShowingAll] = useState(false);
  const buying = meal.ingredients.filter((ingredient) => ingredient.status === "to_buy" || ingredient.status === "missing_now");
  const atHome = meal.ingredients.filter((ingredient) => !buying.includes(ingredient));
  const folded = foldAfter(atHome, isShowingAll ? atHome.length : FROM_HOME_SHOWN_AT_FIRST);
  return (
    <>
      {buying.length > 0 && <h3 className="dish-group">To buy · {buying.length}</h3>}
      {buying.length > 0 && <IngredientList label="To buy" ingredients={buying} />}
      {atHome.length > 0 && <h3 className="dish-group">From home · {atHome.length}</h3>}
      {atHome.length > 0 && <IngredientList label="From home" ingredients={folded.shown} />}
      {folded.hiddenCount > 0 && <Button className="dish-more" onClick={() => setShowingAll(true)}>Show {folded.hiddenCount} more</Button>}
    </>
  );
}

function RecipeSteps({ meal }: { meal: PlannedMeal }) {
  const steps = meal.recipe?.steps ?? [];
  if (steps.length === 0) return <p className="muted">No recipe yet. Ask your AI to add one.</p>;
  return (
    <ol aria-label="Recipe" className="dish-steps">
      {steps.map((step, index) => (
        <li key={index} className="dish-step">{step.text}{step.minutes ? <span className="dish-amount"> · {step.minutes} min</span> : null}</li>
      ))}
    </ol>
  );
}

export function DishSheet({ meal, onClose, onStartCooking }: DishSheetProps) {
  const [isShowingRecipe, setShowingRecipe] = useState(false);
  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  const stepCount = meal.recipe?.steps.length ?? 0;
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-modal="true" aria-label={meal.dish} className="ping-sheet dish-sheet">
        <span className="kicker">{longDate(meal.day)}</span>
        <h2 className="sheet-title">{meal.dish}</h2>
        <div className="dish-facts">{dishFacts(meal).map((fact) => <span key={fact} className="dish-fact">{fact}</span>)}</div>
        <div role="tablist" aria-label="Dish" className="segmented">
          <Button role="tab" aria-selected={!isShowingRecipe} onClick={() => setShowingRecipe(false)}>Ingredients</Button>
          <Button role="tab" aria-selected={isShowingRecipe} onClick={() => setShowingRecipe(true)}>Recipe · {stepCount} {stepCount === 1 ? "step" : "steps"}</Button>
        </div>
        {isShowingRecipe ? <RecipeSteps meal={meal} /> : <Ingredients meal={meal} />}
        <div className="dish-actions">
          {stepCount > 0 && <Button isStrong isPill onClick={onStartCooking}>Start cooking</Button>}
          <Button isPill onClick={onClose}>Close</Button>
        </div>
      </section>
    </>
  );
}
