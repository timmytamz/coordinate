import { Button } from "../../ui/Button";
import type { StepFooterProps } from "./setupGuide.types";

export function StepFooter({ nextLabel, onNext, onSkip }: StepFooterProps) {
  return (
    <div className="toolbar">
      <Button isStrong isPill onClick={onNext}>{nextLabel}</Button>
      {onSkip && <button type="button" className="text-button" onClick={onSkip}>Skip this step</button>}
    </div>
  );
}
