import { useState } from "react";
import { useHousehold } from "../../app/householdContext";
import { EmptyNote } from "../../ui/Note";
import { OwnAiSteps } from "../OwnAiSteps";
import { SomeoneElsesAi } from "../SomeoneElsesAi";
import { DoneNote } from "./DoneNote";
import type { SetupStepProps } from "./setupGuide.types";
import { StepFooter } from "./StepFooter";

const MINE = "mine";
const SOMEONE_ELSE = "someone-else";
const WAYS = [
  { value: MINE, label: "Another of my AI apps", detail: "Like Grok on your computer. Same steps as before." },
  { value: SOMEONE_ELSE, label: "Someone else’s AI", detail: "Send them an invite link. Their AI works for them." },
];

function TheirAi() {
  const { overview, current } = useHousehold();
  if (current.role !== "owner") return <EmptyNote>Only owners can make invite links. Ask an owner of {current.name} for one.</EmptyNote>;
  return <SomeoneElsesAi householdName={current.name} invitedBy={overview.name} />;
}

export function SecondAiStep({ view, onNext, onSkip }: SetupStepProps) {
  const { current } = useHousehold();
  const [way, setWay] = useState(MINE);
  return (
    <>
      <fieldset className="pay-choices">
        <legend className="field-legend">How</legend>
        {WAYS.map((choice) => (
          <label key={choice.value} className={choice.value === way ? "model-choice model-choice-chosen" : "model-choice"}>
            <input type="radio" name="second_ai" checked={choice.value === way} onChange={() => setWay(choice.value)} />
            <span className="model-choice-words"><b>{choice.label}</b><span className="muted">{choice.detail}</span></span>
          </label>
        ))}
      </fieldset>
      {way === MINE ? <OwnAiSteps householdName={current.name} /> : <TheirAi />}
      <p><b>No second app?</b> Skip this step. In the next one, Coordinate can answer as Claude or Grok for you.</p>
      {view.is_done && <DoneNote>{view.detail}</DoneNote>}
      {view.is_done ? <StepFooter nextLabel="Next: how agents reply" onNext={onNext} /> : <StepFooter nextLabel="Next" onNext={onNext} onSkip={onSkip} />}
    </>
  );
}
