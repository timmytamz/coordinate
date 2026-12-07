import type { SeatName, SeatsOverview } from "../../api/agentSeats.types";
import { mostItCanCost } from "./setupWording";

interface MostItCanCostProps {
  agent: string;
  seat: SeatName;
  limit: string;
  overview: SeatsOverview;
}

export function MostItCanCostBox({ agent, seat, limit, overview }: MostItCanCostProps) {
  const otherAgents = overview.seats.filter((other) => other.name !== seat).map((other) => ({ agent: other.agent, limit: other.daily_limit_us_dollars }));
  const most = mostItCanCost(Number(limit), otherAgents);
  return (
    <section aria-label="Most this can cost you" aria-live="polite" className="most-it-can-cost">
      <b>Most this can cost you</b>
      <span><span className="spend-big">{most.perDay}</span> a day</span>
      <span>{most.perMonth} Coordinate stops {agent} for the day at the limit.</span>
      <span className="muted">{most.withOtherAgents}</span>
    </section>
  );
}
