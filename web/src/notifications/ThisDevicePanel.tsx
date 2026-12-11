import type { ReactNode } from "react";
import { notificationsApi } from "../api/notifications";
import { Button } from "../ui/Button";
import { StatusNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { useToast } from "../ui/Toast";
import type { DeviceBanners, DeviceBannerState } from "./bannerSupport.types";

function Situation({ title, detail, children }: { title: string; detail: string; children?: ReactNode }) {
  return (
    <div className="setting-row">
      <span><strong>{title}</strong><span className="muted">{detail}</span></span>
      {children}
    </div>
  );
}

const EXPLAINED: Partial<Record<DeviceBannerState, { title: string; detail: string }>> = {
  "needs-home-screen": { title: "Add Coordinate to your Home Screen first", detail: "In Safari, tap Share › Add to Home Screen, then reopen Coordinate from there (iOS 16.4+)." },
  blocked: { title: "Notifications are blocked", detail: "Enable in Settings › Notifications › Coordinate (iPhone) or your browser’s site settings." },
  unsupported: { title: "This browser can’t show notifications", detail: "Use Chrome, Edge, Firefox, or Safari, or add to Home Screen on iPhone." },
};

export function ThisDevicePanel({ banners }: { banners: DeviceBanners }) {
  const { show } = useToast();
  const { state, turnOn, turnOff } = banners;
  const explained = EXPLAINED[state];
  const sendTest = async () => {
    const { reached } = await notificationsApi.test();
    show({ text: reached === "banner" ? "Test sent. It should pop up in a moment." : "Couldn’t reach this device. Try turning it off and on again." });
  };
  return (
    <Panel title="This device" tone="cream">
      {state === "checking" && <StatusNote>Checking this device…</StatusNote>}
      {state === "off" && <Situation title="Notifications are off here" detail="Turn on to get pings and reminders as banners"><Button isStrong onClick={turnOn}>Turn on</Button></Situation>}
      {state === "asking" && <Situation title="Asking your device…" detail="Choose Allow on the pop-up"><Button isStrong disabled>Turn on</Button></Situation>}
      {state === "failed" && <Situation title="Couldn’t turn on" detail="Check your connection and try again"><Button isStrong onClick={turnOn}>Try again</Button></Situation>}
      {state === "on" && (
        <Situation title="On for this device" detail="Pings and reminders arrive as banners">
          <span className="toolbar"><Button onClick={sendTest}>Send a test</Button><Button onClick={turnOff}>Turn off here</Button></span>
        </Situation>
      )}
      {explained && <Situation {...explained} />}
    </Panel>
  );
}
