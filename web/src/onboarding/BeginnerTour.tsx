import { useState, type ComponentType } from "react";
import type { BeginnerTourProps, TourStepBodyProps } from "./beginnerTour.types";
import { InviteBody } from "./InviteBody";
import { PhoneBody } from "./PhoneBody";
import { PhotosBody } from "./PhotosBody";
import { TourFooter } from "./TourFooter";
import { TourHeader } from "./TourHeader";
import { finishTour } from "./tourMemory";
import { tourStepsFor } from "./tourSteps";
import type { TourStepName } from "./tourSteps.types";
import { TOUR_WORDS } from "./tourWording";
import { WelcomeBody } from "./WelcomeBody";
import { YourAiBody } from "./YourAiBody";

const STEP_BODIES: Record<TourStepName, ComponentType<TourStepBodyProps>> = {
  welcome: WelcomeBody,
  phone: PhoneBody,
  invite: InviteBody,
  "your-ai": YourAiBody,
  photos: PhotosBody,
};

export function BeginnerTour({ householdName, canInvite, onDone }: BeginnerTourProps) {
  const steps = tourStepsFor({ canInvite });
  const [stepIndex, setStepIndex] = useState(0);
  const stepName = steps[stepIndex];
  const Body = STEP_BODIES[stepName];
  const next = () => setStepIndex(stepIndex + 1);
  const finish = () => {
    finishTour();
    onDone();
  };
  return (
    <section className="beginner-tour" aria-label="Beginner tour">
      <TourHeader step={stepIndex + 1} total={steps.length} words={TOUR_WORDS[stepName]} />
      <Body householdName={householdName} onNext={next} />
      <TourFooter
        isFirst={stepIndex === 0}
        isLast={stepIndex === steps.length - 1}
        householdName={householdName}
        onNext={next}
        onBack={() => setStepIndex(stepIndex - 1)}
        onSkip={onDone}
        onFinish={finish}
      />
    </section>
  );
}
