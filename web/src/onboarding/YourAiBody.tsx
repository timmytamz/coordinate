import { OwnAiSteps } from "../agenticMessaging/OwnAiSteps";
import { DoneNote, WaitingNote } from "../agenticMessaging/setup/DoneNote";
import { useHasWaited } from "../agenticMessaging/setup/useEvery";
import type { TourStepBodyProps } from "./beginnerTour.types";
import { useMyAiConnected } from "./useMyAiConnected";

const GIVE_UP_WAITING_AFTER = 5 * 60 * 1000;
const FIRST_THING_TO_SAY = "What’s on in Coordinate today?";

export function YourAiBody({ householdName, onNext }: TourStepBodyProps) {
  const isConnected = useMyAiConnected();
  const hasWaited = useHasWaited(GIVE_UP_WAITING_AFTER, !isConnected);
  if (isConnected) return <DoneNote><b>Your AI is connected.</b> Try saying: {FIRST_THING_TO_SAY}</DoneNote>;
  return (
    <>
      <button type="button" className="text-button" onClick={onNext}>Skip, I’ll use the buttons</button>
      <OwnAiSteps householdName={householdName} sayInChat={FIRST_THING_TO_SAY} />
      {hasWaited
        ? <div role="status" className="note note-problem"><b>Not seeing your AI yet.</b> Check you pasted the whole address and tapped Allow. Or skip and do it later from Help.</div>
        : <WaitingNote><b>Waiting for your AI…</b> This ticks itself off when it connects.</WaitingNote>}
      <p className="muted">No AI app? Skip this. Every screen has buttons too.</p>
    </>
  );
}
