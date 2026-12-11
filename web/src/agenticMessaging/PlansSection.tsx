import type { SeatName, SeatsOverview } from "../api/agentSeats.types";
import { PlanCard } from "./PlanCard";
import { SetUpPlanForm } from "./SetUpPlanForm";

const AGENTS: { name: SeatName; agent: string }[] = [
  { name: "claude", agent: "Claude" },
  { name: "grok", agent: "Grok" },
];

export function PlansSection({ overview, onChanged }: { overview: SeatsOverview; onChanged: () => void }) {
  return (
    <section aria-label="Use your subscriptions" className="plans-section">
      <h3 className="panel-subtitle">Use your subscriptions instead (no API cost)</h3>
      <p className="muted">Coordinate only triggers your plan—no API cost. Takes a few minutes, up to {overview.subscriptions[0]?.most_wakes_an_hour ?? 25} wakes/hour per agent.</p>
      <ul className="seat-list">
        {AGENTS.map(({ name, agent }) => {
          const plan = overview.subscriptions.find((existing) => existing.name === name);
          return plan
            ? <PlanCard key={name} plan={plan} onChanged={onChanged} />
            : <li key={name}><SetUpPlanForm seat={name} agent={agent} onSetUp={onChanged} /></li>;
        })}
      </ul>
    </section>
  );
}
