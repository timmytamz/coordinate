import type { SetupProgress, SetupStepName, SetupStepView } from "../../api/agenticSetup.types";
import type { Resource } from "../../api/useResource.types";
import { Button } from "../../ui/Button";
import { EmptyNote, StatusNote } from "../../ui/Note";
import { Panel } from "../../ui/Panel";
import { SetupMeter } from "./SetupMeter";
import { STEP_HINTS, stepNumber } from "./setupSteps";
import { setupButtonLabel, setupProgressLabel } from "./setupWording";

interface SetupCardProps {
  setup: Resource<SetupProgress>;
  onOpen: (step: SetupStepName) => void;
  onHide: () => void;
}

function StepRow({ view, isNext, onOpen }: { view: SetupStepView; isNext: boolean; onOpen: (step: SetupStepName) => void }) {
  const words = view.detail ?? (view.is_skipped ? "Skipped." : STEP_HINTS[view.step]);
  return (
    <li className={isNext ? "setup-step setup-step-next" : "setup-step"}>
      <span className={view.is_done ? "setup-number setup-number-done" : "setup-number"} aria-hidden="true">{view.is_done ? "✓" : stepNumber(view.step)}</span>
      <span className="setup-step-words">
        <b>{view.title}</b>
        <span className="muted">{words}</span>
        {!view.is_done && <span><Button isStrong={isNext} isPill onClick={() => onOpen(view.step)}>{isNext ? "Start" : "Open"}</Button></span>}
      </span>
    </li>
  );
}

export function SetupCard({ setup, onOpen, onHide }: SetupCardProps) {
  if (setup.isLoading && !setup.value) return <StatusNote>Loading your setup…</StatusNote>;
  if (!setup.value) {
    return (
      <Panel title="Couldn’t load your setup" tone="pink">
        <EmptyNote>Check your connection and try again. Nothing you did is lost.</EmptyNote>
        <div><Button isStrong onClick={setup.reload}>Try again</Button></div>
      </Panel>
    );
  }
  const progress = setup.value;
  if (progress.is_finished) return null;
  if (progress.is_hidden) {
    return <div><Button onClick={() => onOpen(progress.next_step ?? "connect_your_ai")}>{setupButtonLabel(progress.done_count, progress.step_count)}</Button></div>;
  }
  return (
    <Panel title="Get your agents talking" tone="blue">
      <SetupMeter done={progress.done_count} count={progress.step_count} label={setupProgressLabel(progress.done_count, progress.step_count)} />
      <ol className="setup-steps">
        {progress.steps.map((view) => <StepRow key={view.step} view={view} isNext={view.step === progress.next_step} onOpen={onOpen} />)}
      </ol>
      <div><button type="button" className="text-button" onClick={onHide}>Hide setup, I’ll do it later</button></div>
    </Panel>
  );
}
