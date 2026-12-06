import { TALK_PLACE } from "../navigation/places";
import { goTo } from "../navigation/useCurrentPath";
import { Button } from "../ui/Button";

export function LinkFirst({ onClose }: { onClose: () => void }) {
  return (
    <>
      <header className="talk-header">
        <h2 className="talk-title">Talk</h2>
        <Button isPill className="talk-icon-button" aria-label="Close Talk" onClick={onClose}>
          ×
        </Button>
      </header>
      <p>Link your own AI once, then tell Coordinate what needs doing from any page.</p>
      <Button isStrong isPill onClick={() => goTo(TALK_PLACE.path)}>
        Link your AI
      </Button>
    </>
  );
}
