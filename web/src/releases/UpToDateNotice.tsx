import { useState } from "react";
import { releases } from "../api/releases";
import { useResource } from "../api/useResource";
import { WHATS_NEW_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { lastSeenBuild, rememberSeenBuild } from "./seenBuild";
import { shouldSayUpToDate } from "./updateWatch";
import { versionLine } from "./whatsNewWording";

export function UpToDateNotice() {
  const current = useResource(releases.version).value;
  const [isDismissed, setIsDismissed] = useState(false);
  if (!current || isDismissed || !shouldSayUpToDate(lastSeenBuild(), current.build)) return null;
  const dismiss = () => {
    rememberSeenBuild(current.build);
    setIsDismissed(true);
  };
  return (
    <Panel title="You’re on the latest version" tone="plain">
      <p className="muted">{versionLine(current.products)} is installed.</p>
      <div className="form-actions">
        <PlaceLink path={WHATS_NEW_PLACE.path} className="button button-strong" onFollow={dismiss}>See what’s new</PlaceLink>
        <Button onClick={dismiss}>Got it</Button>
      </div>
    </Panel>
  );
}
