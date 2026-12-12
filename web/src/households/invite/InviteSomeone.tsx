import { INVITE_LINK_FAILED } from "./inviteProblems";
import type { ReactNode } from "react";
import { Button } from "../../ui/Button";
import { ProblemNote } from "../../ui/Note";
import { InviteLinkReady } from "./InviteLinkReady";
import { useInviteLink } from "./useInviteLink";

const DEFAULT_HEADING = "Invite someone";

interface InviteSomeoneProps {
  householdName: string;
  heading?: string | null;
  shareLabel?: string;
  extraActions?: ReactNode;
  canStop?: boolean;
}

export function InviteSomeone({ householdName, heading = DEFAULT_HEADING, shareLabel = DEFAULT_HEADING, extraActions, canStop = true }: InviteSomeoneProps) {
  const { state, retry, stop } = useInviteLink();
  return (
    <section aria-label={heading ?? DEFAULT_HEADING} className="invite-someone">
      {heading && <h3>{heading}</h3>}
      <p className="muted">Send one link. They tap it, make an account and they're in.</p>
      {state.status === "making" && <Button isStrong className="button-wide" disabled aria-busy="true">Making your invite…</Button>}
      {state.status === "failed" && (
        <>
          <ProblemNote>{INVITE_LINK_FAILED}</ProblemNote>
          <div className="toolbar"><Button onClick={retry}>Try again</Button>{extraActions}</div>
        </>
      )}
      {state.status === "ready" && <InviteLinkReady householdName={householdName} link={state.link} shareLabel={shareLabel} onStop={canStop ? stop : undefined} extraActions={extraActions} />}
    </section>
  );
}
