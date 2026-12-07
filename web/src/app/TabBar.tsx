import { useCelebrations } from "../motion/CelebrationProvider";
import { phoneBarPlacesFor } from "../navigation/places";
import { useHousehold } from "./householdContext";
import { PlaceLink } from "../navigation/PlaceLink";
import { QuickAddButton } from "../quickAdd/QuickAddButton";

export function TabBar({ currentPath }: { currentPath: string }) {
  const { sounds } = useCelebrations();
  const { current } = useHousehold();
  const tabPlaces = phoneBarPlacesFor(current.is_agentic_household);
  const currentIndex = tabPlaces.findIndex((place) => place.path === currentPath);
  return (
    <nav aria-label="Places" className="tab-bar only-phone">
      {currentIndex >= 0 && <span className={`tab-blob tab-blob-at-${currentIndex}`} aria-hidden="true" />}
      {tabPlaces.map((place) => (
        <PlaceLink key={place.path} path={place.path} isCurrent={place.path === currentPath} className="tab" onFollow={() => sounds.play("bloop")}>
          <place.icon />
          {place.shortLabel}
        </PlaceLink>
      ))}
      <QuickAddButton className="tab tab-add" />
    </nav>
  );
}
