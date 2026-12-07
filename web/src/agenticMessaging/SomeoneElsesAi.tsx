import { invitePageLink } from "../households/invite/inviteMessage";
import { useInviteLink } from "../households/invite/useInviteLink";
import { CopyButton } from "../ui/CopyButton";
import { StatusNote } from "../ui/Note";
import { inviteForSomeoneElsesAi } from "./inviteAnAgent";
import type { SomeoneElsesAiProps } from "./inviteAnAgent.types";

export function SomeoneElsesAi({ householdName, invitedBy }: SomeoneElsesAiProps) {
  const { link } = useInviteLink();
  if (!link) return <StatusNote>Making an invite link…</StatusNote>;
  const message = inviteForSomeoneElsesAi({ householdName, invitedBy, link: invitePageLink(window.location.origin, link.token) });
  return (
    <section aria-label="Invite to send" className="invite-to-send">
      <p>Send this to the <strong>person</strong> whose AI it is. They join, then connect their AI. Their AI works for them, not for you.</p>
      <blockquote className="invite-message">{message}</blockquote>
      <div><CopyButton label="Copy invite" text={message} /></div>
      <p className="muted">The link works for 7 days. Anyone with it can join, so send it only to people you trust.</p>
    </section>
  );
}
