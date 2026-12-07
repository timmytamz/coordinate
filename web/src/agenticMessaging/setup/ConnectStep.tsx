import { useHousehold } from "../../app/householdContext";
import { OwnAiSteps } from "../OwnAiSteps";
import { DoneNote, WaitingNote } from "./DoneNote";
import type { SetupStepProps } from "./setupGuide.types";
import { StepFooter } from "./StepFooter";

export function ConnectStep({ view, onNext, onSkip }: SetupStepProps) {
  const { current } = useHousehold();
  return (
    <>
      <OwnAiSteps householdName={current.name} />
      {view.is_done
        ? <DoneNote>{view.detail} It works for you, and can do only what you can.</DoneNote>
        : <WaitingNote><b>Waiting for your AI to connect…</b> This ticks itself off as soon as it does. You can leave and come back.</WaitingNote>}
      {view.is_done ? <StepFooter nextLabel="Next: add a second AI" onNext={onNext} /> : <StepFooter nextLabel="Next" onNext={onNext} onSkip={onSkip} />}
    </>
  );
}
