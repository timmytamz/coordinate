import { TALK_PLACE } from "../navigation/places";
import { MicIcon } from "../ui/Icons";

export function TellCoordinateBar({ currentPath, onOpen }: { currentPath: string; onOpen: () => void }) {
  if (currentPath === TALK_PLACE.path) return null;
  return (
    <button type="button" className="tell-coordinate" onClick={onOpen}>
      <span>Tell Coordinate…</span>
      <span className="tell-coordinate-mic" aria-hidden="true">
        <MicIcon />
      </span>
    </button>
  );
}
