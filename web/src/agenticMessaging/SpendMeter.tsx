import type { SeatView } from "../api/agentSeats.types";
import { spentShare, usDollars } from "./seatWording";

export function SpendMeter({ seat }: { seat: SeatView }) {
  const share = spentShare(seat);
  const average = seat.replies_today > 0 ? seat.spent_today_us_dollars / seat.replies_today : 0;
  return (
    <div className="spend-meter">
      <p className="spend-amount"><span className="spend-big">{usDollars(seat.spent_today_us_dollars)}</span> of {usDollars(seat.daily_limit_us_dollars)} today</p>
      <meter aria-label={`${seat.agent} spent today`} min={0} max={100} low={80} high={99} optimum={0} value={share} className={`spend-bar${seat.limit_reached ? " spend-bar-full" : ""}`} />
      <p className="muted spend-notes">
        <span>{seat.replies_today} {seat.replies_today === 1 ? "reply" : "replies"} today{seat.replies_today > 0 ? ` · ~${usDollars(average)} each` : ""}</span>
        <span>Starts again at midnight</span>
      </p>
    </div>
  );
}
