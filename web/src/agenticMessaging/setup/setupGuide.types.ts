import type { SetupProgress, SetupStepName, SetupStepView } from "../../api/agenticSetup.types";

export interface SetupStepProps {
  view: SetupStepView;
  progress: SetupProgress;
  onNext: () => void;
  onSkip: () => void;
  onGoTo: (step: SetupStepName) => void;
}

export interface StepFooterProps {
  nextLabel: string;
  onNext: () => void;
  onSkip?: () => void;
}
