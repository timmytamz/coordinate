import { useState } from "react";
import { mcpAddress } from "../people/agentSetup";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { CopyButton } from "../ui/CopyButton";
import { connectApps, SAY_IN_CHAT, SETTINGS_NOT_CHAT } from "./connectSteps";

export function OwnAiSteps({ householdName, sayInChat = SAY_IN_CHAT }: { householdName: string; sayInChat?: string }) {
  const apps = connectApps();
  const [chosenApp, setChosenApp] = useState(apps[0].app);
  const app = apps.find((each) => each.app === chosenApp) ?? apps[0];
  const address = mcpAddress(window.location.origin);
  return (
    <>
      <ChoiceGroup label="Which app" choices={apps.map((each) => ({ value: each.app, label: each.app }))} chosen={app.app} onChoose={setChosenApp} />
      <ol className="invite-steps" aria-label={`Steps for ${app.app}`}>
        <li>
          <strong>Open {app.app === "Other" ? "your AI app’s" : `${app.app}’s`} connector settings</strong>
          {app.open_link && <a className="button button-strong button-pill" href={app.open_link} target="_blank" rel="noopener noreferrer">Open {app.app} connectors ↗</a>}
          <span className="muted">{app.where}</span>
        </li>
        <li>
          <strong>Paste this address</strong>
          <span className="toolbar"><span className="code mono">{address}</span><CopyButton label="Copy address" text={address} /></span>
          <span className="muted">{app.then}</span>
        </li>
        <li><strong>Sign in</strong><span>Then choose {householdName} and tap Allow.</span></li>
        <li>
          <strong>Turn it on in a chat and say:</strong>
          <span className="toolbar"><span className="code mono">{sayInChat}</span><CopyButton label="Copy" text={sayInChat} /></span>
        </li>
      </ol>
      <p role="note" className="invite-warning">{SETTINGS_NOT_CHAT}</p>
    </>
  );
}
