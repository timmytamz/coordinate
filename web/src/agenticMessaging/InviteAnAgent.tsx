import { useState } from "react";
import { useHousehold } from "../app/householdContext";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { EmptyNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { ConnectedAgents } from "./ConnectedAgents";
import { OwnAiSteps } from "./OwnAiSteps";
import { SomeoneElsesAi } from "./SomeoneElsesAi";

const MINE = "mine";
const SOMEONE_ELSE = "someone-else";
const WHOSE = [{ value: MINE, label: "My own AI" }, { value: SOMEONE_ELSE, label: "Someone else’s AI" }];

export function InviteAnAgent({ onBack }: { onBack: () => void }) {
  const { overview, current } = useHousehold();
  const [whose, setWhose] = useState(MINE);
  const isOwner = current.role === "owner";
  return (
    <>
      <div><Button onClick={onBack}>← Agentic Messaging</Button></div>
      <PageHeader kicker="Agentic household" title="Invite an AI agent" />
      <p>An AI joins by being <strong>connected in its app’s settings</strong>, not by reading a message in a chat. Each AI works for one person and can do only what that person can.</p>
      <ChoiceGroup label="Whose AI" choices={WHOSE} chosen={whose} onChoose={setWhose} />
      {whose === MINE && <OwnAiSteps householdName={current.name} />}
      {whose === SOMEONE_ELSE && isOwner && <SomeoneElsesAi householdName={current.name} invitedBy={overview.name} />}
      {whose === SOMEONE_ELSE && !isOwner && <EmptyNote>Only owners can make invite links. Ask an owner of {current.name} for one.</EmptyNote>}
      <ConnectedAgents />
    </>
  );
}
