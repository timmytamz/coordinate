import { useState } from "react";
import type { TunnelStatus } from "../api/household.types";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { ProblemNote, StatusNote } from "../ui/Note";
import { addressOnlyConnector, hiddenConnector } from "./agentSetup";

const CONNECTORS_PAGE = "https://grok.com/connectors";
const RESTART_WITH_TUNNEL = "coordinate --tunnel";

function StartTunnelSteps() {
  return (
    <ol className="steps">
      <li>Install Cloudflare’s free tunnel tool once: <span className="mono">winget install --id Cloudflare.cloudflared</span> (Windows) or <span className="mono">brew install cloudflared</span> (Mac).</li>
      <li>Restart Coordinate with <span className="mono">{RESTART_WITH_TUNNEL}</span>.</li>
      <li>Return here — your Grok address will appear automatically.</li>
    </ol>
  );
}

function GrokAddress({ publicAddress, memberKey }: { publicAddress: string; memberKey: string }) {
  const [isShown, setIsShown] = useState(false);
  const needsKey = memberKey === "YOUR-KEY";
  const fullAddress = addressOnlyConnector(publicAddress, memberKey);
  return (
    <>
      <div className="toolbar">
        <span className="code">{isShown ? fullAddress : hiddenConnector(publicAddress, memberKey)}</span>
        <Button onClick={() => setIsShown(!isShown)} disabled={needsKey}>{isShown ? "Hide" : "Show"}</Button>
        <CopyButton label="Copy Grok address" text={fullAddress} disabled={needsKey} />
      </div>
      {needsKey && <p className="muted">Generate a key above first to fill in your Grok address.</p>}
      <ol className="steps">
        <li><a href={CONNECTORS_PAGE} target="_blank" rel="noreferrer">Open Grok connectors</a>, then New Connector, then Custom.</li>
        <li>Paste the address and save.</li>
        <li>Check it: ask Grok “What’s in my fridge?”</li>
        <li>Send a photo: “Add what you see to my fridge, with best-before dates.”</li>
      </ol>
      <p className="muted">This link includes your private key—don’t share it. If it leaks, make a new key above.</p>
    </>
  );
}

function GrokState({ tunnel, memberKey }: { tunnel: TunnelStatus; memberKey: string }) {
  switch (tunnel.state) {
    case "off":
      return <StartTunnelSteps />;
    case "opening":
      return <StatusNote>Opening a public address. This usually takes about 10 seconds.</StatusNote>;
    case "ready":
      return <GrokAddress publicAddress={tunnel.address} memberKey={memberKey} />;
    case "stopped":
      return (
        <ProblemNote>
          The public address stopped, so Grok can’t reach Coordinate. Close Coordinate and start it again with <span className="mono">{RESTART_WITH_TUNNEL}</span>, then paste the new address into Grok.
        </ProblemNote>
      );
  }
}

export function ConnectGrok({ tunnel, memberKey }: { tunnel: TunnelStatus; memberKey: string }) {
  return (
    <section aria-label="Grok" className="subsection">
      <div className="label">Grok</div>
      <p>Send Grok a photo of your fridge and it adds what it sees, with best-before dates. Grok runs on the internet, so Coordinate needs a public address first.</p>
      <GrokState tunnel={tunnel} memberKey={memberKey} />
    </section>
  );
}
