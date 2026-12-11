import { AuthLayout } from "../../account/AuthLayout";
import { households } from "../../api/account";
import type { JoinedHousehold } from "../../api/account.types";
import { Button } from "../../ui/Button";
import { LoadingPlaceholder } from "../../ui/LoadingPlaceholder";
import { ProblemNote } from "../../ui/Note";
import { useSubmit } from "../../ui/useSubmit";
import { forgetInvite } from "./pendingInvite";
import { invitedLine, useInvitePreview } from "./useInvitePreview";

interface JoinFromLinkProps {
  token: string;
  yourName: string;
  onJoined: (joined: JoinedHousehold) => void;
  onNotNow: () => void;
}

export function JoinFromLink({ token, yourName, onJoined, onNotNow }: JoinFromLinkProps) {
  const { preview, isBroken } = useInvitePreview(token);
  const { submit, problem, isBusy } = useSubmit(async () => {
    const joined = await households.join(token);
    forgetInvite();
    onJoined(joined);
  });
  if (isBroken) {
    return (
      <AuthLayout title="This invite link isn’t working">
        <p className="muted">This invite link expired or was turned off. Ask for a new one.</p>
        <Button isStrong onClick={onNotNow}>Back to Coordinate</Button>
      </AuthLayout>
    );
  }
  if (!preview) return <AuthLayout title="Opening invite"><LoadingPlaceholder label="Checking invite" rows={1} /></AuthLayout>;
  const name = preview.household_name;
  return (
    <AuthLayout title={`Join ${name}?`}>
      <p className="muted">{invitedLine(preview)} You're signed in as {yourName}.</p>
      <form className="form" onSubmit={submit}>
        <Button type="submit" isStrong className="button-wide" disabled={isBusy}>Join {name}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <Button onClick={onNotNow}>Not now</Button>
    </AuthLayout>
  );
}
