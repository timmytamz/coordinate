import { useHousehold } from "../app/householdContext";
import { ExtraPanels } from "../extensions/ExtraPanels";
import { PRIVACY_PLACE } from "../navigation/places";
import { PageHeader } from "../ui/PageHeader";
import { AiAsksPanel } from "./AiAsksPanel";
import { DevicesPanel } from "./DevicesPanel";
import { SecurityActivityPanel } from "./SecurityActivityPanel";
import { SigningInPanel } from "./SigningInPanel";
import { WhoSeesWhatPanel } from "./WhoSeesWhatPanel";
import { YourDataPanel } from "./YourDataPanel";

export function PrivacyPage() {
  const { current } = useHousehold();
  return (
    <>
      <PageHeader kicker="Your account" title="Privacy & security" />
      <p className="muted">You decide who can sign in as you, which apps act for you, and what's kept.</p>
      <div className="panels">
        <SigningInPanel />
        <ExtraPanels path={PRIVACY_PLACE.path} />
        <DevicesPanel />
        <WhoSeesWhatPanel householdName={current.name} />
        <AiAsksPanel />
        <SecurityActivityPanel />
        <YourDataPanel />
      </div>
    </>
  );
}
