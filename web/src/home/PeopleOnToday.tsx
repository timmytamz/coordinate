import { useState } from "react";
import type { Member } from "../api/household.types";
import { Avatar } from "../avatars/Avatar";
import { personLook } from "../avatars/avatarLooks";
import { InviteSomeone } from "../households/invite/InviteSomeone";
import { Button } from "../ui/Button";
import { PlusIcon } from "../ui/Icons";
import { Sheet } from "../ui/Sheet";
import { INVITE_SOMEONE, SHARE_INVITE_LINK } from "./inviteWording";

interface PeopleOnTodayProps {
  people: Member[];
  householdName: string;
  canInvite: boolean;
}

export function PeopleOnToday({ people, householdName, canInvite }: PeopleOnTodayProps) {
  const [isInviting, setIsInviting] = useState(false);
  return (
    <div className="people-on-today">
      <div className="people-faces">
        {people.map((person) => <Avatar key={person.id} look={personLook(person)} label={person.name} size="row" />)}
      </div>
      {canInvite && <Button isPill className="invite-pill" onClick={() => setIsInviting(true)}><PlusIcon /> {INVITE_SOMEONE}</Button>}
      {isInviting && (
        <Sheet title={INVITE_SOMEONE} onClose={() => setIsInviting(false)}>
          <InviteSomeone householdName={householdName} heading={null} shareLabel={SHARE_INVITE_LINK} />
        </Sheet>
      )}
    </div>
  );
}
