import { useState } from "react";
import { DoneNote } from "../agenticMessaging/setup/DoneNote";
import { thisBrowser } from "../notifications/bannerSupport";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { CopyButton } from "../ui/CopyButton";
import { canOfferInstall, offerInstall } from "./installPrompt";
import { PHONE_CHOICES, PHONE_STEPS } from "./phoneSteps";
import { thisDevice } from "./tourSteps";

type PhoneChoice = keyof typeof PHONE_STEPS;

export function PhoneBody() {
  const device = thisDevice();
  const [phone, setPhone] = useState<PhoneChoice>(device === "android" ? "android" : "iphone");
  const [canInstall, setCanInstall] = useState(canOfferInstall);
  const address = window.location.origin;
  if (thisBrowser().isOpenedFromHomeScreen) return <DoneNote>Coordinate is on your Home Screen already. Tap Next.</DoneNote>;
  const install = async () => {
    await offerInstall();
    setCanInstall(false);
  };
  return (
    <>
      {device === "computer" && <p className="toolbar">Open this address on your phone: <span className="code mono">{address}</span><CopyButton label="Copy address" text={address} /></p>}
      <ChoiceGroup label="Your phone" choices={PHONE_CHOICES} chosen={phone} onChoose={(choice) => setPhone(choice as PhoneChoice)} />
      {phone === "android" && canInstall && <Button isStrong isPill onClick={install}>Add to Home Screen</Button>}
      <ol className="invite-steps" aria-label={`Steps for ${phone === "iphone" ? "iPhone" : "Android"}`}>
        {PHONE_STEPS[phone].map((step) => <li key={step}>{step}</li>)}
      </ol>
      <details className="panel panel-plain tour-panel">
        <summary>On a computer?</summary>
        <p>Open the same address in any web browser and bookmark it. Same home, same lists.</p>
      </details>
    </>
  );
}
