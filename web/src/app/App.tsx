import { useEffect, useState } from "react";
import { account } from "../api/account";
import type { AccountOverview } from "../api/account.types";
import { onProblem } from "../api/problems";
import { SignedOutApp } from "../account/SignedOutApp";
import { ExtraSignedInGate } from "../extensions/ExtraSignedInGate";
import { AllowAppPage } from "../apps/AllowAppPage";
import { appSignInRequest } from "../apps/appSignInRequest";
import { forgetHouseholdChoice } from "../session/householdChoice";
import { CelebrationProvider } from "../motion/CelebrationProvider";
import { ToastProvider } from "../ui/Toast";
import { GuestTripApp, isGuestTripPath } from "../trips/GuestTripApp";
import { useCurrentPath } from "../navigation/useCurrentPath";
import { SignedInApp } from "./SignedInApp";
import { StartingUp } from "./StartingUp";

const NOT_LOADED_YET = undefined;

export function App() {
  const path = useCurrentPath();
  if (isGuestTripPath(path)) return <GuestTripApp path={path} />;
  return <HouseholdApp />;
}

function HouseholdApp() {
  const [version, setVersion] = useState(0);
  const [overview, setOverview] = useState<AccountOverview | null | undefined>(NOT_LOADED_YET);
  const refresh = () => setVersion((current) => current + 1);
  useEffect(() => {
    account.overview().then(setOverview, () => setOverview(null));
  }, [version]);
  useEffect(() => onProblem((problem) => problem.kind === "signed_out" && setOverview(null)), []);
  const signOut = async () => {
    await account.signOut().catch(() => undefined);
    forgetHouseholdChoice();
    refresh();
  };
  if (overview === NOT_LOADED_YET) return <StartingUp />;
  const appSignIn = appSignInRequest();
  const canAllow = overview && (overview.households.length > 0 || appSignIn?.inviteToken);
  const signedInApp = (signedIn: AccountOverview) =>
    appSignIn && canAllow ? <AllowAppPage signIn={appSignIn} households={signedIn.households} /> : <SignedInApp overview={signedIn} onChanged={refresh} onSignOut={signOut} />;
  return (
    <ToastProvider>
      <CelebrationProvider>
        {overview ? <ExtraSignedInGate name={overview.name} email={overview.email} onSignOut={signOut}>{signedInApp(overview)}</ExtraSignedInGate> : <SignedOutApp onSignedIn={refresh} />}
      </CelebrationProvider>
    </ToastProvider>
  );
}
