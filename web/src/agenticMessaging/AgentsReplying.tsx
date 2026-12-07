import { useEffect } from "react";

const CHECK_AGAIN_MILLISECONDS = 3000;
const AGENT_NAMES: Record<string, string> = { claude: "Claude", grok: "Grok" };

export function AgentsReplying({ seats, onCheckAgain }: { seats: string[]; onCheckAgain: () => void }) {
  const isReplying = seats.length > 0;
  useEffect(() => {
    if (!isReplying) return undefined;
    const timer = window.setTimeout(onCheckAgain, CHECK_AGAIN_MILLISECONDS);
    return () => window.clearTimeout(timer);
  });
  if (!isReplying) return null;
  const names = seats.map((seat) => AGENT_NAMES[seat] ?? seat).join(" and ");
  return <p role="status" aria-live="polite" className="agents-replying">{names} {seats.length > 1 ? "are" : "is"} replying…</p>;
}
