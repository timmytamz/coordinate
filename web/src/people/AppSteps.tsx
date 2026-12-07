import { isReachableByOthers } from "../households/invite/inviteMessage";
import { CopyButton } from "../ui/CopyButton";
import { connectApps } from "../agenticMessaging/inviteAnAgent";
import { mcpAddress } from "./agentSetup";

const MUSE_STEPS = { app: "Muse", steps: "Ask Muse to add a custom connector › paste › sign in. If it asks for a key, make one on People & agents and type it in Muse's secure key box, never the chat. US only for now." };

const APP_STEPS = connectApps().flatMap((app) => {
  const row = { app: app.app === "Other" ? "Something else" : app.app, steps: `${app.where} › ${app.then}` };
  return app.app === "Other" ? [MUSE_STEPS, row] : [row];
});

export function AppSteps({ origin }: { origin: string }) {
  const address = mcpAddress(origin);
  return (
    <>
      <p>Paste one address into your AI app, then sign in when it asks. No keys to copy.</p>
      <div className="toolbar">
        <span className="code mono">{address}</span>
        <CopyButton label="Copy address" text={address} />
      </div>
      {!isReachableByOthers(origin) && <p className="note">Coordinate only runs on this computer right now, so AI apps on the internet can't reach it. Start it with <span className="mono">coordinate --tunnel</span> to get a public address.</p>}
      <ul className="rows" aria-label="Where to paste it">
        {APP_STEPS.map(({ app, steps }) => (
          <li key={app} className="row"><span><strong>{app}</strong> <span className="muted">{steps}</span></span></li>
        ))}
      </ul>
    </>
  );
}
