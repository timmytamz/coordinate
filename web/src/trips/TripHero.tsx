import type { Trip } from "../api/trips.types";
import { Button } from "../ui/Button";
import { Faces } from "./People";
import { countdownWords, tripDates } from "./tripWords";

interface TripHeroProps {
  trip: Trip;
  onInvite: (() => void) | null;
  onEdit: (() => void) | null;
}

export function TripHero({ trip, onInvite, onEdit }: TripHeroProps) {
  const where = trip.place ? ` · ${trip.place}` : "";
  const activeCount = trip.people.filter((person) => !person.has_left).length;
  return (
    <section aria-label={trip.name} className={`trip-hero tone-${trip.colour}`}>
      <div className="trip-hero-top">
        <span className="trip-countdown">{countdownWords(trip.days_to_go, trip.is_over)}</span>
        <span className="trip-count">{activeCount} {activeCount === 1 ? "person" : "people"}</span>
      </div>
      <h1 className="trip-name">{trip.name}</h1>
      <div className="trip-when">{tripDates(trip.starts_on, trip.ends_on)}{where}</div>
      <div className="trip-hero-foot">
        <Faces people={trip.people} />
        {onEdit && <Button isPill className="trip-invite-button" onClick={onEdit}>Edit trip</Button>}
        {onInvite && <Button isPill className="trip-invite-button" onClick={onInvite}>+ Invite</Button>}
      </div>
    </section>
  );
}
