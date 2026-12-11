import { useState } from "react";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import type { DeviceBanners } from "./bannerSupport.types";
import { invitesToTurnOn } from "./inviteToTurnOn";

const DISMISSED_KEY = "coordinate.banner-invite-dismissed";

export function TurnOnInvite({ banners, getsBanners }: { banners: DeviceBanners; getsBanners: boolean }) {
  const [isDismissed, setIsDismissed] = useState(() => localStorage.getItem(DISMISSED_KEY) === "yes");
  if (!invitesToTurnOn({ deviceState: banners.state, wasDismissed: isDismissed, alreadyGetsBannersSomewhere: getsBanners })) return null;
  const notNow = () => {
    localStorage.setItem(DISMISSED_KEY, "yes");
    setIsDismissed(true);
  };
  return (
    <Panel title="Get pings on this device" tone="cream">
      <p className="muted">Get pings from home and chore reminders. You choose what comes through.</p>
      <div className="toolbar">
        <Button isStrong disabled={banners.state === "asking"} onClick={banners.turnOn}>Turn on notifications</Button>
        <Button onClick={notNow}>Not now</Button>
      </div>
    </Panel>
  );
}
