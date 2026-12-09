import { Button } from "../ui/Button";
import { ALLOWED_WORDS, WAITING_WORDS, allowedTitle, stateLabel, stateTone } from "./asksWording";
import type { AskCardProps } from "./asks.types";

export function AskCard({ ask, onReview, onTakeBack }: AskCardProps) {
  const isWaiting = ask.state === "waiting";
  const title = isWaiting ? ask.wants : allowedTitle(ask);
  return (
    <section aria-label={title} className={isWaiting ? "panel panel-cream ask-card" : "panel panel-plain ask-card"}>
      <span className={`chip tone-${stateTone(ask.state)} ask-state`}>{stateLabel(ask.state)}</span>
      <h2 className="panel-title">{title}</h2>
      <p className="muted">{isWaiting ? WAITING_WORDS : ALLOWED_WORDS}</p>
      <div className="sheet-actions">
        {isWaiting ? <Button isStrong isPill onClick={() => onReview(ask)}>Review</Button> : <Button isPill onClick={() => onTakeBack(ask)}>Take it back</Button>}
      </div>
    </section>
  );
}
