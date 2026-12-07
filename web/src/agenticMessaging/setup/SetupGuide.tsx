import { useState } from "react";
import { agenticSetup } from "../../api/agenticSetup";
import type { SetupStepName } from "../../api/agenticSetup.types";
import { useResource } from "../../api/useResource";
import { Button } from "../../ui/Button";
import { PageHeader } from "../../ui/PageHeader";
import { ConnectStep } from "./ConnectStep";
import { RepliesStep } from "./RepliesStep";
import { SecondAiStep } from "./SecondAiStep";
import type { SetupStepProps } from "./setupGuide.types";
import { SetupMeter } from "./SetupMeter";
import { CHECK_AGAIN_MILLISECONDS, SETUP_STEPS, STEP_SCREEN_WORDS, stepAfter, stepNumber } from "./setupSteps";
import { TestMessageStep } from "./TestMessageStep";
import { useEvery } from "./useEvery";

const STEP_SCREENS: Record<SetupStepName, (props: SetupStepProps) => React.ReactElement> = {
  connect_your_ai: ConnectStep,
  add_a_second_ai: SecondAiStep,
  how_agents_reply: RepliesStep,
  send_a_test_message: TestMessageStep,
};

export function SetupGuide({ firstStep, onClose }: { firstStep: SetupStepName; onClose: () => void }) {
  const [step, setStep] = useState(firstStep);
  const setup = useResource(agenticSetup.progress);
  useEvery(CHECK_AGAIN_MILLISECONDS, setup.reload);
  const goOn = () => {
    const next = stepAfter(step);
    if (next) setStep(next);
    else onClose();
  };
  const skip = async () => {
    const skipped = await agenticSetup.skip(step).then(() => true, () => false);
    if (!skipped) return;
    setup.reload();
    goOn();
  };
  const progress = setup.value;
  const view = progress?.steps.find((each) => each.step === step);
  const Screen = STEP_SCREENS[step];
  return (
    <>
      <div><Button onClick={onClose}>← Agentic Messaging</Button></div>
      <SetupMeter done={stepNumber(step)} count={SETUP_STEPS.length} label={`Step ${stepNumber(step)} of ${SETUP_STEPS.length}`} />
      <PageHeader kicker="Set up your agents" title={STEP_SCREEN_WORDS[step].heading} />
      <p>{STEP_SCREEN_WORDS[step].intro}</p>
      {progress && view && <Screen key={step} view={view} progress={progress} onNext={goOn} onSkip={() => void skip()} onGoTo={setStep} />}
    </>
  );
}
