import type { MealPlan } from "../api/mealPlans.types";
import { Button } from "../ui/Button";
import { budgetWords, money } from "./mealPrepWords";

export function BudgetPanel({ plan }: { plan: MealPlan }) {
  const words = budgetWords(plan);
  return (
    <section aria-label="Budget" className="budget-panel">
      <div className="budget-head">
        <span className="budget-label">To buy, estimated</span>
        {words.budget && <span className="budget-limit">{words.budget}</span>}
      </div>
      <span className="budget-spend">{words.spend}</span>
      {words.standing && <span className={`budget-standing${words.isOver ? " budget-over" : ""}`}>{words.standing}</span>}
      {words.isOver && <p className="budget-hint">Ask your AI to swap a dish or stay under {money(plan.budget ?? 0)}.</p>}
    </section>
  );
}

export function ToBuyForMealPrep({ plan, onBought }: { plan: MealPlan; onBought: (entryId: string) => void }) {
  const waiting = plan.to_buy.filter((entry) => !entry.bought);
  if (waiting.length === 0) return null;
  return (
    <>
      <h3 className="dish-group">To buy · {waiting.length}</h3>
      <ul aria-label="To buy for meal prep" className="shopping-rows">
        {waiting.map((entry) => (
          <li key={entry.id} className="shopping-row">
            <div className="shopping-row-text">
              <strong>{entry.name}</strong>
              <span className="muted">{[entry.amount, entry.for_days.length > 0 && `for ${entry.for_days.join(", ")}`, entry.sent_to && `sent to ${entry.sent_to}`].filter(Boolean).join(" · ")}</span>
            </div>
            <span className="dish-amount">{entry.estimated_cost === null ? "price needed" : `about ${money(entry.estimated_cost)}`}</span>
            <Button isPill aria-label={`Bought ${entry.name}`} onClick={() => onBought(entry.id)}>Bought</Button>
          </li>
        ))}
      </ul>
    </>
  );
}

export function AlreadyAtHome({ plan }: { plan: MealPlan }) {
  if (plan.from_home.length === 0) return null;
  return (
    <>
      <h3 className="dish-group">Already at home · {plan.from_home.length}</h3>
      <ul aria-label="Already at home" className="shopping-rows">
        {plan.from_home.map((item) => (
          <li key={item.item_id} className="shopping-row">
            <div className="shopping-row-text">
              <strong>{item.name}</strong>
              <span className="muted">{[item.amount, item.place].filter(Boolean).join(" · ")}</span>
            </div>
            {item.for_days.length > 0 && <span className="dish-amount">for {item.for_days.join(", ")}</span>}
          </li>
        ))}
      </ul>
    </>
  );
}

export function MealPrepFirstRun() {
  return (
    <section className="meal-prep-first-run">
      <h2 className="sheet-title">What do you fancy this week?</h2>
      <p>Tell your AI what you’d like to eat and your budget. It checks what’s already at home, plans the days, and adds only what’s missing here.</p>
      <p className="meal-prep-example">“Dinners for two, Monday to Friday, $120. Use up the chicken. Tacos one night.”</p>
      <span className="muted">Works with any AI app connected to Coordinate.</span>
    </section>
  );
}
