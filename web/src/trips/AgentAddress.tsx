import { useState } from "react";
import { trips } from "../api/trips";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";

export function AgentAddress({ tripId, agentPath }: { tripId: string; agentPath: string }) {
  const [path, setPath] = useState(agentPath);
  const [isBusy, setIsBusy] = useState(false);
  const address = `${window.location.origin}${path}`;
  const makeNew = async () => {
    setIsBusy(true);
    try {
      setPath((await trips.newAgentAddress(tripId)).agent_path);
    } finally {
      setIsBusy(false);
    }
  };
  return (
    <section aria-label="Plan with your own AI" className="trip-ai panel-plain">
      <b>Plan with your own AI</b>
      <p className="trip-small">Add this connector URL to your AI app. It only accesses this trip—keep it private.</p>
      <div className="trip-address">
        <span className="trip-address-text" aria-label="AI address">{address}</span>
        <CopyButton label="Copy" text={address} />
      </div>
      <Button className="trip-text-button" disabled={isBusy} onClick={makeNew}>{isBusy ? "Making a new address…" : "Make a new address"}</Button>
    </section>
  );
}
