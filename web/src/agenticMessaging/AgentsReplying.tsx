import { useEffect } from "react";

const CHECK_AGAIN_MILLISECONDS = 3000;
const CHECK_PLANS_AGAIN_MILLISECONDS = 15000;
const AGENT_NAMES: Record<string, string> = { claude: "Claude", grok: "Grok" };

function joined(names: string[]): string {
  return `${names.join(" and ")} ${names.length > 1 ? "are" : "is"}`;
}

interface AgentsReplyingProps {
  seats: string[];
  onTheirWay: string[];
  onCheckAgain: () => void;
}

export function AgentsReplying({ seats, onTheirWay, onCheckAgain }: AgentsReplyingProps) {
  const isReplying = seats.length > 0;
  const isWaiting = isReplying || onTheirWay.length > 0;
  useEffect(() => {
    if (!isWaiting) return undefined;
    const timer = window.setTimeout(onCheckAgain, isReplying ? CHECK_AGAIN_MILLISECONDS : CHECK_PLANS_AGAIN_MILLISECONDS);
    return () => window.clearTimeout(timer);
  }, [isWaiting, isReplying, onCheckAgain]);
  if (isReplying) return <p role="status" aria-live="polite" className="agents-replying">{joined(seats.map((seat) => AGENT_NAMES[seat] ?? seat))} replying…</p>;
  if (onTheirWay.length > 0) return <p role="status" aria-live="polite" className="agents-replying">{joined(onTheirWay)} on the way, woken on your plan. This usually takes a few minutes.</p>;
  return null;
}
