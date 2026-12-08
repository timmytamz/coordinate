import { Button } from "../ui/Button";
import type { TourFooterProps } from "./beginnerTour.types";

export function TourFooter({ isFirst, isLast, householdName, onNext, onBack, onSkip, onFinish }: TourFooterProps) {
  if (isFirst) {
    return (
      <div className="toolbar">
        <Button isStrong isPill onClick={onNext}>Show me how</Button>
        <button type="button" className="text-button" onClick={onSkip}>Skip, I’ll look around</button>
      </div>
    );
  }
  return (
    <div className="toolbar">
      {isLast ? <Button isStrong isPill onClick={onFinish}>Go to {householdName}</Button> : <Button isStrong isPill onClick={onNext}>Next</Button>}
      <Button isPill onClick={onBack}>Back</Button>
      {!isLast && <button type="button" className="text-button" onClick={onSkip}>Skip the tour</button>}
    </div>
  );
}
