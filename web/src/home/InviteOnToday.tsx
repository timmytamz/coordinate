import { useState } from "react";
import type { Member } from "../api/household.types";
import { useHousehold } from "../app/householdContext";
import { InviteCard } from "./InviteCard";
import { hideInviteCard, isInviteCardHidden } from "./inviteCardMemory";
import { invitePromptOnToday } from "./invitePromptOnToday";
import { PeopleOnToday } from "./PeopleOnToday";

export function InviteOnToday({ people }: { people: Member[] }) {
  const { current } = useHousehold();
  const [isCardHidden, setIsCardHidden] = useState(() => isInviteCardHidden(current.id));
  const prompt = invitePromptOnToday({ isOwner: current.role === "owner", peopleCount: people.length, isCardHidden });
  const notNow = () => {
    hideInviteCard(current.id);
    setIsCardHidden(true);
  };
  if (prompt === "card") return <InviteCard householdName={current.name} onNotNow={notNow} />;
  return <PeopleOnToday people={people} householdName={current.name} canInvite={prompt === "button"} />;
}
