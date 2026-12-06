import { trips } from "../api/trips";
import { useResource } from "../api/useResource";
import { countdownWords, tripDates } from "./tripWords";
import { openTrip } from "./useTripChoice";

export function NextTripCard() {
  const list = useResource(trips.list);
  const next = list.value?.find((trip) => !trip.is_over);
  if (!list.value) return null;
  if (!next) {
    return (
      <a href="/trips" className="trip-teaser" onClick={(event) => (event.preventDefault(), openTrip(null))}>
        Going somewhere? Plan a trip or event together ›
      </a>
    );
  }
  return (
    <a href={`/trips?trip=${next.id}`} aria-label={`Next trip: ${next.name}`} className={`trip-card tone-${next.colour}`} onClick={(event) => (event.preventDefault(), openTrip(next.id))}>
      <span className="trip-countdown">{countdownWords(next.days_to_go, next.is_over)}</span>
      <span className="trip-card-name">{next.name}</span>
      <span className="trip-when">{tripDates(next.starts_on, next.ends_on)}</span>
    </a>
  );
}
