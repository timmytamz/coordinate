import { agentSeats } from "../api/agentSeats";
import type { PlanView } from "../api/agentSeats.types";
import { Button } from "../ui/Button";
import { planState } from "./planWording";

export function PlanCard({ plan, onChanged }: { plan: PlanView; onChanged: () => void }) {
  const remove = async () => {
    await agentSeats.removePlan(plan.name);
    onChanged();
  };
  return (
    <li aria-label={`${plan.agent} plan`} className={`seat-card seat-${plan.name}`}>
      <div className="seat-head">
        <span className="seat-avatar" aria-hidden="true">{plan.agent[0]}</span>
        <span className="seat-who"><b>{plan.agent} on {plan.owner}’s plan</b><span className="muted">Wakes {plan.wakes}. No API cost.</span></span>
        <span className={plan.stopped_working ? "seat-state problem" : "seat-state"}>{planState(plan)}</span>
      </div>
      {plan.is_yours && <div className="seat-actions"><Button isDanger onClick={remove}>Remove</Button></div>}
    </li>
  );
}
