import { useEffect, useState } from "react";
import { AuthLayout } from "../account/AuthLayout";
import { apps } from "../api/apps";
import type { AppConsent } from "../api/apps.types";
import type { HouseholdSummary } from "../api/account.types";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { ProblemNote, StatusNote } from "../ui/Note";
import { problemText } from "../ui/problemText";
import { refusalAddress } from "./appSignInRequest";
import type { AppSignInRequest } from "./appSignInRequest.types";
import { HouseholdChoice } from "./HouseholdChoice";
import { invitedLine } from "../households/invite/useInvitePreview";
import { useHouseholdToAllow } from "./useHouseholdToAllow";

interface AllowAppPageProps {
  signIn: AppSignInRequest;
  households: HouseholdSummary[];
}

function useConsent(signIn: AppSignInRequest) {
  const [consent, setConsent] = useState<AppConsent | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    apps.consent(signIn.clientId, signIn.returnAddress).then(setConsent, (error) => setProblem(problemText(error)));
  }, [signIn.clientId, signIn.returnAddress]);
  return { consent, problem };
}

export function AllowAppPage({ signIn, households }: AllowAppPageProps) {
  const { consent, problem } = useConsent(signIn);
  const { preview, householdId, setHouseholdId, householdName, householdForApproval } = useHouseholdToAllow(households, signIn.inviteToken);
  const [isBusy, setIsBusy] = useState(false);
  const [allowProblem, setAllowProblem] = useState<string | null>(null);
  if (problem) return <AuthLayout title="Connect an AI app"><ProblemNote>{problem}</ProblemNote></AuthLayout>;
  if (!consent) return <AuthLayout title="Connect an AI app"><LoadingPlaceholder label="Loading app details" rows={2} /></AuthLayout>;
  const allow = async () => {
    setAllowProblem(null);
    setIsBusy(true);
    try {
      const approval = { client_id: signIn.clientId, redirect_uri: signIn.returnAddress, code_challenge: signIn.challenge, code_challenge_method: signIn.challengeMethod, state: signIn.state, household_id: await householdForApproval() };
      window.location.assign((await apps.approve(approval)).redirect_to);
    } catch (error) {
      setAllowProblem(problemText(error));
      setIsBusy(false);
    }
  };
  return (
    <AuthLayout title={`Let ${consent.name} use ${householdName ?? "Coordinate"}?`}>
      <StatusNote>
        <strong>{consent.name}</strong> wants to connect to Coordinate and will return you to <strong className="returns-to">{consent.returns_to}</strong>. Coordinate hasn’t verified this app—only allow it if you started this yourself.
      </StatusNote>
      {preview && <StatusNote><strong>{invitedLine(preview)}</strong> Everyone in {preview.household_name} can see what {consent.name} does there.</StatusNote>}
      {!householdName && <HouseholdChoice households={households} chosenId={householdId} onChoose={setHouseholdId} />}
      <p className="muted">It can view and update your chores, inventory, shopping list, and notes, but never see your password or recovery code.</p>
      {allowProblem && <ProblemNote>{allowProblem}</ProblemNote>}
      <div className="toolbar">
        <Button isStrong disabled={isBusy} onClick={allow}>{preview ? `Join ${preview.household_name} and allow` : "Allow"}</Button>
        <Button disabled={isBusy} onClick={() => window.location.assign(refusalAddress(signIn))}>Cancel</Button>
      </div>
    </AuthLayout>
  );
}
