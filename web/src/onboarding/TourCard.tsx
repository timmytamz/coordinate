import { Button } from "../ui/Button";
import type { TourCardProps } from "./tourCard.types";

const CARD_TITLE = "New here? Take the tour";

export function TourCard({ onStart, onHide }: TourCardProps) {
  return (
    <section aria-label={CARD_TITLE} className="panel panel-cream tour-card">
      <h2 className="panel-title">{CARD_TITLE}</h2>
      <p>5 short steps: your phone, your people, your AI.</p>
      <div className="toolbar">
        <Button isStrong isPill onClick={onStart}>Start the tour</Button>
        {onHide && <button type="button" className="text-button" onClick={onHide}>Not now</button>}
      </div>
    </section>
  );
}
