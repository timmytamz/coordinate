import { useState } from "react";
import { TALK_PLACE } from "../navigation/places";
import { ChevronDownIcon, MicIcon } from "../ui/Icons";
import { isTellCoordinateSmall, rememberTellCoordinateSmall } from "./tellCoordinateSize";

export function TellCoordinateBar({ currentPath, onOpen }: { currentPath: string; onOpen: () => void }) {
  const [isSmall, setIsSmall] = useState(isTellCoordinateSmall);
  const resize = (small: boolean) => {
    rememberTellCoordinateSmall(small);
    setIsSmall(small);
  };
  if (currentPath === TALK_PLACE.path) return null;
  if (isSmall) {
    return (
      <button type="button" className="tell-coordinate-small" aria-label="Show Tell Coordinate" onClick={() => resize(false)}>
        <MicIcon />
      </button>
    );
  }
  return (
    <div className="tell-coordinate">
      <button type="button" className="tell-coordinate-open" onClick={onOpen}>
        <span>Tell Coordinate…</span>
        <span className="tell-coordinate-mic" aria-hidden="true">
          <MicIcon />
        </span>
      </button>
      <button type="button" className="tell-coordinate-shrink" aria-label="Make Tell Coordinate smaller" onClick={() => resize(true)}>
        <ChevronDownIcon />
      </button>
    </div>
  );
}
