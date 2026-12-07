import { clockTime } from "../time/formatting";

export function WhoAndWhen({ from, at }: { from: string; at: string }) {
  return (
    <div className="message-who">
      <b>{from}</b>
      <span className="mono muted">{clockTime(at)}</span>
    </div>
  );
}
