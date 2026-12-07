import { useState } from "react";
import { trips } from "../api/trips";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";

export function AgentAddress({ tripId, agentPath }: { tripId: string; agentPath: string }) {
  const [path, setPath] = useState(agentPath);
  const address = `${window.location.origin}${path}`;
  const makeNew = async () => setPath((await trips.newAgentAddress(tripId)).agent_path);
  return (
    <section aria-label="Plan with your own AI" className="trip-ai panel-plain">
      <b>Plan with your own AI</b>
      <p className="trip-small">Add this address to Claude, ChatGPT, Grok or Gemini as a connector. It can only see and change this trip. Keep it private, like a password.</p>
      <div className="trip-address">
        <span className="trip-address-text" aria-label="AI address">{address}</span>
        <CopyButton label="Copy" text={address} />
      </div>
      <Button className="trip-text-button" onClick={makeNew}>Make a new address</Button>
    </section>
  );
}
