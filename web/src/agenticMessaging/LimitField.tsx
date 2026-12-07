import type { ModelChoice } from "../api/agentSeats.types";
import { repliesForLimit } from "./seatWording";

interface LimitFieldProps {
  agent: string;
  limit: string;
  onChange: (limit: string) => void;
  choice: ModelChoice | undefined;
}

export function LimitField({ agent, limit, onChange, choice }: LimitFieldProps) {
  return (
    <label className="field">
      Most {agent} can spend a day
      <span className="limit-row">
        <span className="mono">US$</span>
        <input className="input limit-input" inputMode="decimal" value={limit} onChange={(event) => onChange(event.target.value)} />
        <span className="muted">{repliesForLimit(Number(limit), choice)}</span>
      </span>
      <span className="muted">Coordinate stops {agent} for the day at this amount. Your AI company bills you.</span>
    </label>
  );
}
