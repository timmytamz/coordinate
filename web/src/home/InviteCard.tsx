import { InviteSomeone } from "../households/invite/InviteSomeone";
import { Button } from "../ui/Button";
import { INVITE_CARD_HEADING, SHARE_INVITE_LINK } from "./inviteWording";

export function InviteCard({ householdName, onNotNow }: { householdName: string; onNotNow: () => void }) {
  return (
    <div className="panel panel-blue invite-card">
      <InviteSomeone householdName={householdName} heading={INVITE_CARD_HEADING} shareLabel={SHARE_INVITE_LINK} canStop={false} extraActions={<Button onClick={onNotNow}>Not now</Button>} />
    </div>
  );
}
