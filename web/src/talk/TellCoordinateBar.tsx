import { PlaceLink } from "../navigation/PlaceLink";
import { MicIcon } from "../ui/Icons";
import { TALK_PLACE } from "../navigation/places";

export function TellCoordinateBar({ currentPath }: { currentPath: string }) {
  if (currentPath === TALK_PLACE.path) return null;
  return (
    <PlaceLink path={TALK_PLACE.path} className="tell-coordinate">
      <span>Tell Coordinate…</span>
      <span className="tell-coordinate-mic">
        <MicIcon />
      </span>
    </PlaceLink>
  );
}
