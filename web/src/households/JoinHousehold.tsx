import { useState } from "react";
import { households } from "../api/account";
import type { JoinedHousehold } from "../api/account.types";
import { AuthLayout } from "../account/AuthLayout";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote, StatusNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { ClaimSomeoneFromBefore } from "./ClaimSomeoneFromBefore";
import { JoinFromLink } from "./invite/JoinFromLink";
import { forgetInvite, isInviteLink } from "./invite/pendingInvite";

const WHAT_A_CODE_LOOKS_LIKE = "12 letters and numbers, like ABCD-EFGH-2345. Capitals, spaces and dashes don't matter.";

interface JoinHouseholdProps {
  onBack: () => void;
  onOpen: (householdId: string) => void;
  invitedCode?: string | null;
  yourName?: string;
}

function Joined({ joined, onOpen }: { joined: JoinedHousehold; onOpen: (householdId: string) => void }) {
  const { id, name } = joined.household;
  return (
    <AuthLayout title={`You're in ${name}`}>
      <p className="muted">You can now share chores, the fridge and the shopping list with everyone in {name}.</p>
      <ClaimSomeoneFromBefore householdId={id} people={joined.unclaimed_people} />
      <Button isStrong onClick={() => onOpen(id)}>Go to {name}</Button>
    </AuthLayout>
  );
}

export function JoinHousehold({ onBack, onOpen, invitedCode, yourName = "" }: JoinHouseholdProps) {
  const [joined, setJoined] = useState<JoinedHousehold | null>(null);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    setJoined(await households.join(String(form.get("code"))));
    forgetInvite();
  });
  if (joined) return <Joined joined={joined} onOpen={onOpen} />;
  if (isInviteLink(invitedCode ?? null)) return <JoinFromLink token={invitedCode as string} yourName={yourName} onJoined={setJoined} onNotNow={onBack} />;
  return (
    <AuthLayout title="Join a household">
      {invitedCode && <StatusNote>From your invite</StatusNote>}
      <form className="form" onSubmit={submit}>
        <Field label="Join code" name="code" hint={WHAT_A_CODE_LOOKS_LIKE} autoCapitalize="characters" autoCorrect="off" spellCheck={false} autoComplete="off" required defaultValue={invitedCode ?? undefined} />
        <Button type="submit" isStrong disabled={isBusy}>Join</Button>
        <Button onClick={onBack}>Back</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </AuthLayout>
  );
}
