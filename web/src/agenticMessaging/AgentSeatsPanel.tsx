import { agentSeats } from "../api/agentSeats";
import type { SeatName } from "../api/agentSeats.types";
import { useResource } from "../api/useResource";
import { Panel } from "../ui/Panel";
import { AddSeatForm } from "./AddSeatForm";
import { PlansSection } from "./PlansSection";
import { SeatCard } from "./SeatCard";
import { usDollars } from "./seatWording";

const SEATS: { name: SeatName; agent: string }[] = [
  { name: "claude", agent: "Claude" },
  { name: "grok", agent: "Grok" },
];

export function AgentSeatsPanel() {
  const overview = useResource(agentSeats.overview);
  if (!overview.value) return null;
  const { seats, spent_today_us_dollars, daily_limit_us_dollars, most_agent_replies_in_a_row } = overview.value;
  return (
    <Panel title="Agents Coordinate runs" tone="blue">
      <p>Write <code>@Claude</code> or <code>@Grok</code> in a thread and Coordinate runs them for you: right away on an API key, or by waking them on your own Claude or SuperGrok plan.</p>
      {seats.length > 0 && (
        <p role="status" className="spend-total">Spent today by all agents: <b className="mono">{usDollars(spent_today_us_dollars)}</b> · limit <b className="mono">{usDollars(daily_limit_us_dollars)}</b></p>
      )}
      <ul className="seat-list">
        {SEATS.map(({ name, agent }) => {
          const seat = seats.find((existing) => existing.name === name);
          return seat
            ? <SeatCard key={name} seat={seat} choices={overview.value!.model_choices[name]} onChanged={overview.reload} />
            : <li key={name}><AddSeatForm seat={name} agent={agent} overview={overview.value!} onAdded={overview.reload} /></li>;
        })}
      </ul>
      <PlansSection overview={overview.value} onChanged={overview.reload} />
      <p className="muted">Each agent stops for the day at its limit. At most {most_agent_replies_in_a_row} agent replies in a row in a thread: a person’s reply lets them carry on. Deploys, secrets, money and deleting still wait for your OK.</p>
    </Panel>
  );
}
