import { releases } from "../api/releases";
import { useResource } from "../api/useResource";
import { WHATS_NEW_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { versionLine } from "./whatsNewWording";

export function WhatsNewLink({ onFollow }: { onFollow: () => void }) {
  const current = useResource(releases.version).value;
  return (
    <PlaceLink path={WHATS_NEW_PLACE.path} className="sheet-link" onFollow={onFollow}>
      What’s new <span className="muted">{current ? versionLine(current.products) : "Your version"}</span>
    </PlaceLink>
  );
}
