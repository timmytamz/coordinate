import { privacy } from "../api/privacy";
import type { SignedInDevice } from "../api/privacy.types";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { Panel } from "../ui/Panel";
import { useToast } from "../ui/Toast";
import { whenText } from "./privacyWording";

function DeviceRow({ device, onSignOut }: { device: SignedInDevice; onSignOut: (device: SignedInDevice) => void }) {
  return (
    <li className="row">
      <span><strong>{device.name}</strong> <span className="muted">{device.is_this_device ? "This device · now" : `Last used ${whenText(device.last_used_at)}`}</span></span>
      <span className="row-end">
        {device.is_this_device ? <span className="chip tone-butter">This device</span> : <Button aria-label={`Sign out ${device.name}`} onClick={() => onSignOut(device)}>Sign out</Button>}
      </span>
    </li>
  );
}

export function DevicesPanel() {
  const devices = useResource(privacy.devices);
  const toast = useToast();
  const listed = devices.value ?? [];
  const signOut = async (device: SignedInDevice) => {
    await privacy.signOutDevice(device.id);
    toast.show({ text: `${device.name} is signed out. It will need your password (and code) to get back in.` });
    devices.reload();
  };
  const signOutOthers = async () => {
    await privacy.signOutOthers();
    toast.show({ text: "Every other device is signed out." });
    devices.reload();
  };
  return (
    <Panel title="Where you're signed in" tone="plain" count={listed.length}>
      <p className="muted">If you don't recognise one, sign it out and change your password.</p>
      {devices.isLoading && <LoadingPlaceholder label="Finding your devices" rows={2} />}
      <ul className="rows" aria-label="Signed-in devices">
        {listed.map((device) => <DeviceRow key={device.id} device={device} onSignOut={signOut} />)}
      </ul>
      {listed.length > 1 && <div className="toolbar"><Button onClick={signOutOthers}>Sign out everywhere else</Button></div>}
    </Panel>
  );
}
